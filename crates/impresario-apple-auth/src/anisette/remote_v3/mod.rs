mod state;
mod websocket;

use std::sync::Arc;
use web_time::SystemTime;

use base64::prelude::*;
use plist_macro::plist;
use reqwest::{
    ClientBuilder,
    header::{CONTENT_TYPE, HeaderMap, HeaderValue},
};
use reqwest_middleware::ClientBuilder as MwClientBuilder;
use rootcause::option_ext::OptionExt;
use rootcause::prelude::*;
use serde::Deserialize;
use tracing::{debug, info, warn};

use crate::anisette::remote_v3::websocket::AppWebSocket;
use crate::anisette::{AnisetteClientInfo, AnisetteData, AnisetteProvider};
use crate::anisette::{
    AnisetteDataResponse,
    remote_v3::{state::AnisetteState, websocket::WsMessage},
};
use crate::auth::grandslam::GrandSlam;
use crate::util::plist::PlistDataExtract;
use crate::util::storage::{SideloadingStorage, new_storage};

pub const DEFAULT_ANISETTE_V3_URL: &str = "https://ani.jkcoxson.com";
pub const ANISETTE_STATE_KEY: &str = "anisette_state";

pub struct RemoteV3AnisetteProvider {
    pub state: Option<AnisetteState>,
    url: String,
    storage: Box<dyn SideloadingStorage>,
    serial_number: String,
    client: reqwest_middleware::ClientWithMiddleware,
    websocket_proxy: Option<String>,
    /// When true the provider refuses to create, replace or overwrite the
    /// stored device identity. Used when reopening a saved Apple session,
    /// whose developer token is bound to that identity.
    preserve_identity: bool,
}

impl RemoteV3AnisetteProvider {
    /// Create a new RemoteV3AnisetteProvider with the given URL and config path
    ///
    /// # Arguments
    /// - `url`: The URL of the remote anisette service
    /// - `storage`: The storage backend for anisette data
    /// - `serial_number`: The serial number of the device
    pub fn new(
        url: &str,
        storage: Box<dyn SideloadingStorage>,
        serial_number: String,
    ) -> Result<Self, Report> {
        Ok(Self {
            state: None,
            url: url.to_string(),
            storage,
            serial_number,
            client: Self::build_reqwest_client(None)?,
            websocket_proxy: None,
            preserve_identity: false,
        })
    }

    pub fn set_websocket_proxy(mut self, websocket_proxy: Option<String>) -> Result<Self, Report> {
        self.websocket_proxy = websocket_proxy;
        self.client = Self::build_reqwest_client(self.websocket_proxy.clone())?;
        Ok(self)
    }

    fn build_reqwest_client(
        websocket_proxy: Option<String>,
    ) -> Result<reqwest_middleware::ClientWithMiddleware, Report> {
        // reqwest is built with `rustls-no-provider`, so constructing a client
        // panics unless the ring provider is installed. Install it here so
        // standalone provider construction (including tests) does not depend
        // on another caller having run first.
        crate::init_tls();
        if let Some(websocket_proxy) = websocket_proxy {
            use crate::auth::middleware::WasmProxyMiddleware;

            let client = ClientBuilder::new().build()?;

            Ok(MwClientBuilder::new(client)
                .with(WasmProxyMiddleware::new(websocket_proxy))
                .build())
        } else {
            let client = ClientBuilder::new().build()?;

            Ok(MwClientBuilder::new(client).build())
        }
    }

    pub fn with_defaults() -> Result<Self, Report> {
        Self::new(
            DEFAULT_ANISETTE_V3_URL,
            Box::new(new_storage()),
            "0".to_string(),
        )
    }

    pub fn set_url(mut self, url: &str) -> RemoteV3AnisetteProvider {
        self.url = url.to_string();
        self
    }

    pub fn set_storage(mut self, storage: Box<dyn SideloadingStorage>) -> RemoteV3AnisetteProvider {
        self.storage = storage;
        self
    }

    pub fn set_serial_number(mut self, serial_number: String) -> RemoteV3AnisetteProvider {
        self.serial_number = serial_number;
        self
    }

    /// Pin this provider to the anisette identity already saved in storage.
    ///
    /// Apple binds a saved developer session (`xcode.auth` token and `spd`) to
    /// the machine identity that created it. Reopening a session must
    /// therefore never silently replace `anisette.bin`: a missing state or a
    /// server `-45061` rejection is returned as an error instead, and only an
    /// explicit new login may provision a fresh identity.
    pub fn require_stored_identity(mut self) -> Result<Self, Report> {
        let stored = self
            .storage
            .retrieve_data(ANISETTE_STATE_KEY)
            .context("Failed to read the stored anisette state")?;
        let Some(stored) = stored.filter(|bytes| !bytes.is_empty()) else {
            bail!(
                "No stored anisette device identity was found; sign in again with `impresario account login --force`"
            );
        };
        let state: AnisetteState =
            plist::from_bytes(&stored).context("Failed to parse the stored anisette state")?;
        if !state.is_provisioned() {
            bail!(
                "The stored anisette device identity is not provisioned; sign in again with `impresario account login --force`"
            );
        }
        self.state = Some(state);
        self.preserve_identity = true;
        Ok(self)
    }
}

#[cfg_attr(feature = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(feature = "wasm"), async_trait::async_trait)]
impl AnisetteProvider for RemoteV3AnisetteProvider {
    async fn get_anisette_data(&self) -> Result<AnisetteDataResponse, Report> {
        self.fetch_headers(None).await
    }

    async fn resync(&self, sim: &str) -> Result<AnisetteDataResponse, Report> {
        self.fetch_headers(Some(sim)).await
    }

    // Can be hardcoded, but apple is changing things so much nowadays it makes more sense to just get it from the server
    async fn get_client_info(&self) -> Result<AnisetteClientInfo, Report> {
        let mut info = self
            .client
            .get(format!("{}/v3/client_info", self.url))
            .send()
            .await
            .context("Failed to request /v3/client_info from anisette server")?
            .error_for_status()
            .context("anisette server returned an error for /v3/client_info")?
            .json::<AnisetteClientInfo>()
            .await
            .context("Failed to parse /v3/client_info response")?;
        info.client_info = crate::anisette::normalize_apple_client_info(&info.client_info);

        // let info = AnisetteClientInfo {
        //     client_info:
        //         "<Pixel 7> <Android;14;UQ1A.240205.002> <com.apple.AuthKit/1 (com.apple.akd/1.0)>"
        //             .to_string(),
        //     user_agent: "akd/1.0 CFNetwork/808.1.4".to_string(),
        // };
        Ok(info)
    }

    async fn provision(&mut self, gs: &Arc<GrandSlam>, force_reset: bool) -> Result<(), Report> {
        if self.preserve_identity {
            if force_reset {
                bail!(
                    "The anisette server rejected the stored device identity (-45061); refusing to replace it because the saved Apple session is bound to it. Restore the anisette server state or run `impresario account login --force` to sign in again with a new identity"
                );
            }
            if self
                .state
                .as_ref()
                .is_some_and(AnisetteState::is_provisioned)
            {
                return Ok(());
            }
            bail!(
                "The stored anisette device identity is missing or not provisioned; sign in again with `impresario account login --force`"
            );
        }
        self.get_client_info().await?;
        self.get_state(gs, force_reset).await?;
        Ok(())
    }

    fn identity_fingerprint(&self) -> Option<String> {
        self.state
            .as_ref()
            .filter(|state| state.is_provisioned())
            .map(AnisetteState::identity_fingerprint)
    }
}

impl RemoteV3AnisetteProvider {
    async fn fetch_headers(&self, sim: Option<&str>) -> Result<AnisetteDataResponse, Report> {
        let Some(state) = self.state.as_ref() else {
            if self.preserve_identity {
                bail!(
                    "The stored anisette device identity is missing; sign in again with `impresario account login --force`"
                );
            }
            return Ok(AnisetteDataResponse::NeedsProvisioning);
        };

        let Some(adi_pb) = state.adi_pb.as_ref() else {
            if self.preserve_identity {
                bail!(
                    "The stored anisette device identity is not provisioned; sign in again with `impresario account login --force`"
                );
            }
            return Ok(AnisetteDataResponse::NeedsProvisioning);
        };

        let client_info = self.get_client_info().await?;

        let mut body = serde_json::json!({
            "identifier": BASE64_STANDARD.encode(state.keychain_identifier),
            "adi_pb": BASE64_STANDARD.encode(adi_pb),
        });
        if let Some(sim) = sim {
            body["sim"] = serde_json::Value::String(sim.to_string());
            body["device_id"] = serde_json::Value::String(state.get_device_id());
            body["md_lu"] = serde_json::Value::String(hex::encode(state.get_md_lu()));
        }

        let headers = self
            .client
            .post(format!("{}/v3/get_headers", self.url))
            .header(CONTENT_TYPE, "application/json")
            .body(body.to_string())
            .send()
            .await?
            .error_for_status()?
            .json::<AnisetteHeaders>()
            .await?;

        match headers {
            AnisetteHeaders::Headers {
                machine_id,
                one_time_password,
                routing_info,
            } => Ok(AnisetteDataResponse::Data(AnisetteData {
                machine_id,
                one_time_password,
                routing_info,
                _device_description: client_info.client_info.clone(),
                device_unique_identifier: state.get_device_id(),
                _local_user_id: hex::encode(state.get_md_lu()),
                generated_at: SystemTime::now(),
            })),
            AnisetteHeaders::GetHeadersError { message } => {
                if message.contains("-45061") {
                    if self.preserve_identity {
                        return Err(report!(
                            "The anisette server rejected the stored device identity as not provisioned (-45061); refusing to replace it because the saved Apple session is bound to it. Retry the same anisette server or run `impresario account login --force` to sign in again with a new identity"
                        )
                        .attach(message));
                    }
                    warn!("Server says anisette not provisioned");
                    return Ok(AnisetteDataResponse::IncorrectlyProvisioned);
                }
                Err(report!("Failed to get anisette headers").attach(message))
            }
        }
    }

    async fn get_state(
        &mut self,
        gs: &Arc<GrandSlam>,
        force_reset: bool,
    ) -> Result<&mut AnisetteState, Report> {
        if self.preserve_identity {
            if force_reset {
                bail!(
                    "Refusing to replace the stored anisette device identity; run `impresario account login --force` to sign in again"
                );
            }
            if !self
                .state
                .as_ref()
                .is_some_and(AnisetteState::is_provisioned)
            {
                bail!(
                    "The stored anisette device identity is missing or not provisioned; sign in again with `impresario account login --force`"
                );
            }
            return Ok(self.state.as_mut().ok_or_report()?);
        }
        if force_reset {
            warn!("Resetting anisette state");
            self.state = Some(AnisetteState::new());
        } else if self.state.is_none() {
            if let Ok(Some(state)) = &self.storage.retrieve_data(ANISETTE_STATE_KEY) {
                if let Ok(state) = plist::from_bytes(state) {
                    info!("Loaded existing anisette state");
                    self.state = Some(state);
                } else {
                    warn!("Failed to parse existing anisette state, starting fresh");
                    self.state = Some(AnisetteState::new());
                }
            } else {
                info!("No existing anisette state found");
                self.state = Some(AnisetteState::new());
            }
        }

        let state = self.state.as_mut().ok_or_report()?;
        if !state.is_provisioned() {
            info!("Provisioning required...");
            Self::provision(state, gs, &self.url, self.websocket_proxy.as_deref())
                .await
                .context("Failed to provision")?;
        }
        let buf = Vec::new();
        let mut writer = std::io::BufWriter::new(buf);
        plist::to_writer_xml(&mut writer, &state)?;
        self.storage
            .store_data(ANISETTE_STATE_KEY, &writer.into_inner()?)?;

        Ok(state)
    }

    async fn provisioning_headers(state: &AnisetteState) -> Result<HeaderMap, Report> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "X-Apple-I-MD-LU",
            HeaderValue::from_str(&hex::encode(state.get_md_lu()))?,
        );
        // headers.insert(
        //     "X-Apple-I-Client-Time",
        //     HeaderValue::from_str(
        //         &Utc::now()
        //             .round_subsecs(0)
        //             .format("%+")
        //             .to_string()
        //             .replace("+00:00", "Z"),
        //     )?,
        // );
        // headers.insert("X-Apple-I-TimeZone", HeaderValue::from_static("UTC"));
        // headers.insert("X-Apple-Locale", HeaderValue::from_static("en_US"));
        headers.insert(
            "X-Mme-Device-Id",
            HeaderValue::from_str(&state.get_device_id())?,
        );

        Ok(headers)
    }
    async fn provision(
        state: &mut AnisetteState,
        gs: &Arc<GrandSlam>,
        url: &str,
        proxy_url: Option<&str>,
    ) -> Result<(), Report> {
        let start_provisioning = gs.get_url("midStartProvisioning")?;
        let end_provisioning = gs.get_url("midFinishProvisioning")?;

        let websocket_url = format!("{}/v3/provisioning_session", url)
            .replace("https://", "wss://")
            .replace("http://", "ws://");

        debug!("Starting provisioning at {}", websocket_url);
        // let (mut ws_stream, _) = timeout(
        //     Duration::from_secs(30),
        //     tokio_tungstenite::connect_async(&websocket_url),
        // )
        // .await
        // .map_err(|_| {
        //     report!("Timed out connecting to provisioning socket. Try a different anisette server.")
        // })
        // .context("Failed to connect to provisioning socket")?
        // .context("Failed to connect to provisioning socket")?;

        let mut ws = AppWebSocket::connect(&websocket_url, proxy_url)
            .await
            .context("Failed to connect to provisioning socket")?;

        debug!("Connected to provisioning socket");

        loop {
            let Some(msg) = ws.next().await else { continue };
            let msg = msg?;

            let text = match msg {
                WsMessage::Close => bail!("Provisioning socket closed unexpectedly"),
                WsMessage::Text(t) => t,
            };

            debug!("Received provisioning message: {}", text);
            let provision_msg: ProvisioningMessage = serde_json::from_str(&text)?;

            match provision_msg {
                ProvisioningMessage::GiveIdentifier => {
                    ws.send_text(
                        serde_json::json!({
                            "identifier": BASE64_STANDARD.encode(state.keychain_identifier),
                        })
                        .to_string(),
                    )
                    .await
                    .context("Failed to send identifier")?;
                }
                ProvisioningMessage::GiveStartProvisioningData => {
                    let body = plist!(dict {
                        "Header": {},
                        "Request": {}
                    });

                    let response = gs
                        .plist_request(
                            &start_provisioning,
                            &body,
                            Some(Self::provisioning_headers(state).await?),
                            None,
                        )
                        .await
                        .context("Failed to send start provisioning request")?;

                    let spim = response
                        .get_str("spim")
                        .context("Start provisioning response missing spim")?;

                    ws.send_text(
                        serde_json::json!({
                            "spim": spim,
                        })
                        .to_string(),
                    )
                    .await
                    .context("Failed to send start provisioning data")?;
                }
                ProvisioningMessage::GiveEndProvisioningData { cpim } => {
                    let body = plist!(dict {
                        "Header": {},
                        "Request": {
                            "cpim": cpim,
                        }
                    });

                    let response = gs
                        .plist_request(
                            &end_provisioning,
                            &body,
                            Some(Self::provisioning_headers(state).await?),
                            None,
                        )
                        .await
                        .context("Failed to send end provisioning request")?;

                    ws.send_text(
                        serde_json::json!({
                            "ptm": response
                                .get_str("ptm")
                                .context("End provisioning response missing ptm")?,
                            "tk": response
                                .get_str("tk")
                                .context("End provisioning response missing tk")?,
                        })
                        .to_string(),
                    )
                    .await
                    .context("Failed to send start provisioning data")?;
                }
                ProvisioningMessage::ProvisioningSuccess { adi_pb } => {
                    state.adi_pb = Some(BASE64_STANDARD.decode(adi_pb)?);
                    ws.close().await?;
                    info!("Provisioning successful");
                    break;
                }
                ProvisioningMessage::Timeout => bail!("Anisette provisioning timed out"),
                ProvisioningMessage::InvalidIdentifier => {
                    bail!("Anisette provisioning failed: invalid identifier")
                }
                ProvisioningMessage::StartProvisioningError { message } => {
                    return Err(
                        report!("Anisette provisioning failed: start provisioning error")
                            .attach(message),
                    );
                }
                ProvisioningMessage::EndProvisioningError { message } => {
                    return Err(
                        report!("Anisette provisioning failed: end provisioning error")
                            .attach(message),
                    );
                }
            }
        }

        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(tag = "result")]
enum ProvisioningMessage {
    GiveIdentifier,
    GiveStartProvisioningData,
    GiveEndProvisioningData { cpim: String },
    ProvisioningSuccess { adi_pb: String },
    Timeout,
    InvalidIdentifier,
    StartProvisioningError { message: String },
    EndProvisioningError { message: String },
}

#[derive(Deserialize)]
#[serde(tag = "result")]
enum AnisetteHeaders {
    GetHeadersError {
        message: String,
    },
    Headers {
        #[serde(rename = "X-Apple-I-MD-M")]
        machine_id: String,
        #[serde(rename = "X-Apple-I-MD")]
        one_time_password: String,
        #[serde(rename = "X-Apple-I-MD-RINFO")]
        routing_info: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::storage::InMemoryStorage;
    use serde_json::json;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct SharedStorage(Arc<Mutex<InMemoryStorage>>);

    impl SideloadingStorage for SharedStorage {
        fn store(&self, key: &str, value: &str) -> Result<(), Report> {
            self.0.lock().unwrap().store(key, value)
        }

        fn retrieve(&self, key: &str) -> Result<Option<String>, Report> {
            self.0.lock().unwrap().retrieve(key)
        }

        fn delete(&self, key: &str) -> Result<(), Report> {
            self.0.lock().unwrap().delete(key)
        }
    }

    fn store_identity(storage: &SharedStorage, state: &AnisetteState) -> Vec<u8> {
        let mut bytes = Vec::new();
        plist::to_writer_xml(&mut bytes, state).unwrap();
        storage.store_data(ANISETTE_STATE_KEY, &bytes).unwrap();
        storage.retrieve_data(ANISETTE_STATE_KEY).unwrap().unwrap()
    }

    fn sample_state() -> AnisetteState {
        AnisetteState {
            keychain_identifier: [7; 16],
            adi_pb: Some(vec![1, 2, 3, 4]),
        }
    }

    fn run<T>(future: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    fn read_request(stream: &mut std::net::TcpStream) -> String {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let read = stream.read(&mut chunk).unwrap_or(0);
            if read == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..read]);
            let text = String::from_utf8_lossy(&buf);
            if let Some(end) = text.find("\r\n\r\n") {
                let length = text[..end]
                    .lines()
                    .find_map(|line| {
                        let (key, value) = line.split_once(':')?;
                        key.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())?
                    })
                    .unwrap_or(0);
                if buf.len() >= end + 4 + length {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn spawn_headers_server(headers_reply: serde_json::Value) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let Ok(mut stream) = stream else { break };
                let request = read_request(&mut stream);
                let path = request.split_whitespace().nth(1).unwrap_or("");
                let reply = if path == "/v3/client_info" {
                    json!({
                        "client_info": "<PC> <Windows;6.2(0,0);9200> <com.apple.AuthKit/1>",
                        "user_agent": "akd/1.0 CFNetwork/808.1.4"
                    })
                } else {
                    headers_reply.clone()
                }
                .to_string();
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                    reply.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        url
    }

    #[test]
    fn stored_identity_is_required_and_round_trips() {
        let storage = SharedStorage::default();
        let provider = RemoteV3AnisetteProvider::new(
            "http://127.0.0.1:9",
            Box::new(storage.clone()),
            "0".into(),
        )
        .unwrap();
        let error = match provider.require_stored_identity() {
            Ok(_) => panic!("missing identity must fail"),
            Err(error) => error,
        };
        assert!(
            error
                .to_string()
                .contains("No stored anisette device identity")
        );

        let state = sample_state();
        let stored = store_identity(&storage, &state);
        let provider = RemoteV3AnisetteProvider::new(
            "http://127.0.0.1:9",
            Box::new(storage.clone()),
            "0".into(),
        )
        .unwrap()
        .require_stored_identity()
        .unwrap();
        assert_eq!(
            provider.state.as_ref().unwrap().keychain_identifier,
            [7; 16]
        );
        assert_eq!(
            provider.identity_fingerprint(),
            Some(state.identity_fingerprint())
        );
        assert_eq!(
            storage.retrieve_data(ANISETTE_STATE_KEY).unwrap().unwrap(),
            stored
        );
    }

    #[test]
    fn pinned_provider_refuses_45061_without_replacing_the_stored_identity() {
        crate::init();
        crate::init_tls();
        let storage = SharedStorage::default();
        let state = sample_state();
        let before = store_identity(&storage, &state);
        let url = spawn_headers_server(json!({
            "result": "GetHeadersError",
            "message": "ADI Login error: -45061"
        }));
        let provider = RemoteV3AnisetteProvider::new(&url, Box::new(storage.clone()), "0".into())
            .unwrap()
            .require_stored_identity()
            .unwrap();
        let error = match run(provider.get_anisette_data()) {
            Ok(response) => panic!("expected rejection, got {response:?}"),
            Err(error) => error,
        };
        let text = format!("{error}");
        assert!(text.contains("-45061"), "{text}");
        assert!(text.contains("refusing to replace"), "{text}");
        assert_eq!(
            storage.retrieve_data(ANISETTE_STATE_KEY).unwrap().unwrap(),
            before
        );

        let reloaded = RemoteV3AnisetteProvider::new(&url, Box::new(storage.clone()), "0".into())
            .unwrap()
            .require_stored_identity()
            .unwrap();
        assert_eq!(
            reloaded.identity_fingerprint(),
            Some(state.identity_fingerprint())
        );
    }

    #[test]
    fn unpinned_provider_still_marks_45061_for_login_reprovisioning() {
        crate::init();
        crate::init_tls();
        let storage = SharedStorage::default();
        store_identity(&storage, &sample_state());
        let url = spawn_headers_server(json!({
            "result": "GetHeadersError",
            "message": "-45061 not provisioned"
        }));
        let mut provider =
            RemoteV3AnisetteProvider::new(&url, Box::new(storage.clone()), "0".into()).unwrap();
        provider.state = Some(sample_state());
        let response = run(provider.get_anisette_data()).unwrap();
        assert!(matches!(
            response,
            AnisetteDataResponse::IncorrectlyProvisioned
        ));
    }
}
