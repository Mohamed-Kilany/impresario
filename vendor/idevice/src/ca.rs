// Jackson Coxson
// Inspired by pymobiledevice3

use std::str::FromStr;

use rsa::{
    Pkcs1v15Sign, PrivateKey, PublicKey,
    pkcs1::{DecodeRsaPublicKey, EncodeRsaPublicKey},
    pkcs8::{EncodePrivateKey, LineEnding},
    sha2::{Digest, Sha256},
};
use sha1::{Digest as Sha1Digest, Sha1};
use x509_cert::{
    Certificate, TbsCertificate, Version,
    der::{
        Any, Encode, EncodePem,
        asn1::{BitString, GeneralizedTime, Null, OctetString},
    },
    ext::{
        AsExtension, Extension,
        pkix::{BasicConstraints, KeyUsage, KeyUsages, SubjectKeyIdentifier},
    },
    name::Name,
    serial_number::SerialNumber,
    spki::{AlgorithmIdentifierOwned, ObjectIdentifier, SubjectPublicKeyInfoOwned},
    time::{Time, Validity},
};

/// `rsaEncryption`, the SPKI algorithm for an RSA public key.
const RSA_ENCRYPTION: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.1");
/// `sha256WithRSAEncryption`, the signature algorithm `rsa` signs with.
const SHA256_WITH_RSA: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.11");

#[derive(Clone, Debug)]
pub struct CaReturn {
    pub host_cert: Vec<u8>,
    pub dev_cert: Vec<u8>,
    pub private_key: Vec<u8>,
}

pub fn make_cert(
    signing_key: &PrivateKey,
    public_key: &PublicKey,
    common_name: Option<&str>,
) -> Result<Certificate, Box<dyn std::error::Error>> {
    // Create subject/issuer name
    let name = match common_name {
        Some(name) => Name::from_str(&format!("CN={name}"))?,
        None => Name::default(),
    };

    // Set validity (10 years). We avoid `Validity::from_now` because it
    // calls `std::time::SystemTime::now()`, which panics at runtime on
    // wasm32-unknown-unknown. `web-time` is a zero-cost alias on native
    // and uses `Date.now()` on wasm.
    let lifetime = std::time::Duration::from_secs(
        365 * 9 * 12 * 31 * 24 * 60 * 60, // idk like 9 years
    );
    let now_unix = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_err(|e| format!("system time before unix epoch: {e}"))?;
    let then_unix = now_unix + lifetime;
    let validity = Validity {
        not_before: Time::GeneralTime(GeneralizedTime::from_unix_duration(now_unix)?),
        not_after: Time::GeneralTime(GeneralizedTime::from_unix_duration(then_unix)?),
    };

    let signature_algorithm = AlgorithmIdentifierOwned {
        oid: SHA256_WITH_RSA,
        parameters: Some(Any::from(Null)),
    };

    let pkcs1 = public_key.to_pkcs1_der()?;
    let subject_public_key_info = SubjectPublicKeyInfoOwned {
        algorithm: AlgorithmIdentifierOwned {
            oid: RSA_ENCRYPTION,
            parameters: Some(Any::from(Null)),
        },
        subject_public_key: BitString::from_bytes(pkcs1.as_bytes())?,
    };

    // The same extensions x509-cert's `Profile::Root` builds: subject key
    // identifier (SHA-1 of the key bits), basic constraints CA, key usage
    // keyCertSign | cRLSign.
    let mut extensions: Vec<Extension> = Vec::with_capacity(3);
    let key_id: [u8; 20] =
        <Sha1 as Sha1Digest>::digest(subject_public_key_info.subject_public_key.raw_bytes()).into();
    extensions.push(
        SubjectKeyIdentifier(OctetString::new(key_id.as_slice())?)
            .to_extension(&name, &extensions)?,
    );
    extensions.push(
        BasicConstraints {
            ca: true,
            path_len_constraint: None,
        }
        .to_extension(&name, &extensions)?,
    );
    extensions.push(
        KeyUsage(KeyUsages::KeyCertSign | KeyUsages::CRLSign).to_extension(&name, &extensions)?,
    );

    let tbs = TbsCertificate {
        version: Version::V3,
        serial_number: SerialNumber::new(&[1])?,
        signature: signature_algorithm.clone(),
        issuer: name.clone(),
        validity,
        subject: name,
        subject_public_key_info,
        issuer_unique_id: None,
        subject_unique_id: None,
        extensions: Some(extensions),
    };

    let digest = Sha256::digest(tbs.to_der()?);
    let signature =
        signing_key.sign_with_rng(&mut rand::rng(), Pkcs1v15Sign::new::<Sha256>(), &digest)?;

    Ok(Certificate {
        tbs_certificate: tbs,
        signature_algorithm,
        signature: BitString::from_bytes(&signature)?,
    })
}

// Equivalent to dump_cert
fn dump_cert(cert: &Certificate) -> Result<String, Box<dyn std::error::Error>> {
    let b = cert.to_pem(LineEnding::LF)?;
    Ok(b)
}

pub(crate) fn generate_certificates(
    device_public_key_pem: &[u8],
    private_key: Option<PrivateKey>,
) -> Result<CaReturn, Box<dyn std::error::Error>> {
    // Load device public key
    let device_public_key = PublicKey::from_pkcs1_pem(std::str::from_utf8(device_public_key_pem)?)?;

    // Generate or use provided private key
    let private_key = match private_key {
        Some(p) => p,
        None => PrivateKey::new(&mut rand::rng(), 2048)?,
    };

    // Create CA cert
    let ca_public_key = private_key.to_public_key();
    let ca_cert = make_cert(&private_key, &ca_public_key, None)?;

    // Create device cert
    let dev_cert = make_cert(&private_key, &device_public_key, Some("Device"))?;

    Ok(CaReturn {
        host_cert: dump_cert(&ca_cert)?.into_bytes(),
        dev_cert: dump_cert(&dev_cert)?.into_bytes(),
        private_key: private_key
            .to_pkcs8_pem(LineEnding::LF)?
            .as_bytes()
            .to_vec(),
    })
}
