package com.impresario.agent

import impresario.v1.Impresario.EvidenceClass
import impresario.v1.Impresario.ProbeAssertion
import impresario.v1.Impresario.ProbeClaim
import impresario.v1.Impresario.ProbeCommand
import impresario.v1.Impresario.ProbeConfidence
import impresario.v1.Impresario.ProbeKind
import impresario.v1.Impresario.ProbeResult
import impresario.v1.Impresario.Selector
import impresario.v1.Impresario.SelectorStrategy
import impresario.v1.Impresario.VerdictState
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ProbeTest {
    private fun selector(value: String = "piece"): Selector =
        Selector.newBuilder()
            .setStrategy(SelectorStrategy.ANDROID_ID)
            .setValue(value)
            .build()

    private fun claim(id: String): ProbeClaim =
        ProbeClaim.newBuilder().setClaim(id).build()

    private fun assertion(property: String, operator: String, value: String): ProbeAssertion =
        ProbeAssertion.newBuilder()
            .setProperty(property)
            .setOperator(operator)
            .setValue(value)
            .build()

    private fun command(
        kind: ProbeKind,
        claims: List<ProbeClaim> = emptyList(),
        assertions: List<ProbeAssertion> = emptyList(),
        windowMs: Int = 300,
        minConfidence: ProbeConfidence? = null,
    ): ProbeCommand {
        val builder = ProbeCommand.newBuilder()
            .setKind(kind)
            .setSelector(selector())
            .addAllClaims(claims)
            .addAllAssertions(assertions)
            .setWindowMs(windowMs)
        if (minConfidence != null) builder.setMinConfidence(minConfidence)
        return builder.build()
    }

    private fun collect(
        driver: FakeDriver,
        command: ProbeCommand,
    ): ProbeResult = runBlocking {
        ProbeCollector(driver, driver, System::currentTimeMillis)
            .collect(command, timeoutMs = 500)
    }

    private fun verdict(result: ProbeResult, claim: String): VerdictState =
        result.verdictsList.first { it.claim == claim }.verdict

    @Test
    fun playerUsesMediaSessionStateAndProperties() {
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            media = MediaSnapshot(
                state = "Playing",
                positionSeconds = 12.5,
                durationSeconds = 120.0,
                rate = 1.0,
                volume = 0.8,
                muted = false,
                widthPx = 1920,
                heightPx = 1080,
            )
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Playing")),
                assertions = listOf(
                    assertion("position", ">=", "12"),
                    assertion("resolution", "=", "1080"),
                ),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "state=Playing"))
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "property.position"))
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "property.resolution"))
        assertTrue(result.evidenceList.any { it.source == "media_session" })
    }

    @Test
    fun playerWithoutASnapshotNeverInventsState() {
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Playing")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "state=Playing"))
        assertTrue(result.evidenceList.none { it.source == "media_session" })
    }

    @Test
    fun missingPieceContradictsStateAuthoritatively() {
        val driver = FakeDriver().apply {
            // The selector intentionally matches nothing.
            media = MediaSnapshot(state = "Playing")
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Playing")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_FAIL, verdict(result, "state=Playing"))
        assertTrue(
            result.evidenceList.any {
                it.source == "a11y_tree" &&
                    it.class_ == impresario.v1.Impresario.EvidenceClass.EVIDENCE_CLASS_AUTHORITATIVE
            },
        )
    }

    @Test
    fun mediaDrmDumpEvidenceIsSystemAndNeedsCorroboration() {
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            drm = DrmSnapshot(enabled = true, provider = "Widevine")
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_DRM,
                claims = listOf(
                    claim("drm.enabled=true"),
                    claim("drm.provider=Widevine"),
                ),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "drm.enabled=true"))
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "drm.provider=Widevine"))
        assertTrue(
            result.evidenceList.any {
                it.source == "media_drm" && it.class_ == EvidenceClass.EVIDENCE_CLASS_SYSTEM
            },
        )
    }

    @Test
    fun hooklessAudioAndAdvancingSurfaceCorroboratePlaying() {
        val layer = "SurfaceView - com.example.piece/com.example.piece.PlayerActivity#0"
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            audio = AudioPlaybackSnapshot(
                hasPlayer = true,
                playing = true,
                states = listOf("started"),
                usages = listOf("USAGE_MEDIA"),
                playerTypes = listOf("android.media.MediaPlayer"),
            )
            surfaces = listOf(
                SurfaceSnapshot(
                    layers = listOf(layer),
                    videoLayer = layer,
                    widthPx = 1920,
                    heightPx = 1080,
                    bufferSlot = 0,
                    bufferHandle = "0x1000",
                ),
                SurfaceSnapshot(
                    layers = listOf(layer),
                    videoLayer = layer,
                    widthPx = 1920,
                    heightPx = 1080,
                    bufferSlot = 1,
                    bufferHandle = "0x2000",
                ),
            )
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Playing")),
                assertions = listOf(assertion("resolution", "=", "1080")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "state=Playing"))
        // A single SYSTEM observation reaches inferred, below the default
        // corroborated threshold.
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "property.resolution"))
        assertTrue(result.evidenceList.any { it.source == "audio_playback" })
        assertTrue(result.evidenceList.any { it.source == "surfaceflinger" })

        val inferred = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Playing")),
                assertions = listOf(assertion("resolution", "=", "1080")),
                minConfidence = ProbeConfidence.PROBE_CONFIDENCE_INFERRED,
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(inferred, "property.resolution"))
    }

    @Test
    fun hooklessPausedCorroboratesPausedAudioAndStaticSurface() {
        val layer = "SurfaceView - com.example.piece/com.example.piece.PlayerActivity#0"
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            audio = AudioPlaybackSnapshot(
                hasPlayer = true,
                playing = false,
                states = listOf("paused"),
            )
            surfaces = listOf(
                SurfaceSnapshot(
                    layers = listOf(layer),
                    videoLayer = layer,
                    bufferSlot = 2,
                    bufferHandle = "0x5000",
                ),
                SurfaceSnapshot(
                    layers = listOf(layer),
                    videoLayer = layer,
                    bufferSlot = 2,
                    bufferHandle = "0x5000",
                ),
            )
        }
        val paused = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Paused"), claim("state=Playing")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(paused, "state=Paused"))
        assertEquals(VerdictState.VERDICT_STATE_FAIL, verdict(paused, "state=Playing"))
    }

    @Test
    fun hooklessDrmNeedsCorroboratedSystemSignals() {
        val layer = "SurfaceView - com.example.piece/com.example.piece.PlayerActivity#0"
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            resources = MediaResourceSnapshot(
                codecs = listOf("OMX.example.secure.video.decoder"),
                codecTypes = listOf("video-codec"),
                secureCodec = true,
                drmSessions = 1,
            )
            surface = SurfaceSnapshot(
                layers = listOf(layer),
                videoLayer = layer,
                secure = true,
                protectedContent = true,
                widthPx = 1920,
                heightPx = 1080,
            )
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_DRM,
                claims = listOf(claim("drm.enabled=true")),
                assertions = listOf(assertion("secure", "=", "true")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "drm.enabled=true"))
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "property.secure"))
        val drmEvidence = result.evidenceList.filter { "drm.enabled=true" in it.supportsList }
        assertEquals(
            setOf("media_drm", "media_codec", "surfaceflinger"),
            drmEvidence.map { it.source }.toSet(),
        )
        assertTrue(drmEvidence.all { it.class_ == EvidenceClass.EVIDENCE_CLASS_SYSTEM })
    }

    @Test
    fun hooklessDrmDoesNotInferFromAbsence() {
        val layer = "SurfaceView - com.example.piece/com.example.piece.PlayerActivity#0"
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            resources = MediaResourceSnapshot(
                codecs = listOf("OMX.example.video.decoder"),
                codecTypes = listOf("video-codec"),
                secureCodec = false,
                drmSessions = 0,
            )
            surface = SurfaceSnapshot(
                layers = listOf(layer),
                videoLayer = layer,
                secure = false,
                protectedContent = false,
            )
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_DRM,
                claims = listOf(claim("drm.enabled=true"), claim("drm.enabled=false")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "drm.enabled=true"))
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "drm.enabled=false"))
        assertTrue(result.evidenceList.none { it.source == "media_drm" || it.source == "media_codec" })
    }

    @Test
    fun hookOriginsKeepEvidenceProvenance() {
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            media = MediaSnapshot(state = "Playing", origin = "app_hook")
            drm = DrmSnapshot(enabled = true, provider = "Widevine", origin = "app_hook")
        }
        val player = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_PLAYER,
                claims = listOf(claim("state=Playing")),
            ),
        )
        assertTrue(player.evidenceList.any { it.source == "app_hook" })
        assertTrue(player.evidenceList.none { it.source == "media_session" })

        val drm = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_DRM,
                claims = listOf(claim("drm.enabled=true"), claim("drm.provider=Widevine")),
            ),
        )
        assertTrue(drm.evidenceList.any { it.source == "app_hook" })
        assertTrue(drm.evidenceList.none { it.source == "media_drm" })
    }

    @Test
    fun showingCombinesCoverageVisibilityAndOptionalHook() {
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece", bounds = Rect(0, 0, 100, 100))
            coverage = 72.0
            showing = ShowingSnapshot(
                decoded = true,
                source = "https://cdn.example/movie.m3u8",
            )
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_SHOWING,
                claims = listOf(
                    claim("showing=present"),
                    claim("showing.coverage>=50%"),
                    claim("showing.decoded=true"),
                    claim("showing.source~movie.m3u8"),
                ),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "showing=present"))
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "showing.coverage>=50%"))
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "showing.decoded=true"))
        assertEquals(VerdictState.VERDICT_STATE_PASS, verdict(result, "showing.source~movie.m3u8"))
        assertTrue(result.evidenceList.any { it.source == "screenshot_region" })
        assertTrue(result.evidenceList.any { it.source == "app_hook" })
    }

    @Test
    fun showingWithoutHookLeavesDecodedUnverifiable() {
        val driver = FakeDriver().apply {
            addNode("piece", selector = "androidId:piece")
            coverage = 60.0
        }
        val result = collect(
            driver,
            command(
                ProbeKind.PROBE_KIND_SHOWING,
                claims = listOf(claim("showing.decoded=true")),
            ),
        )
        assertEquals(VerdictState.VERDICT_STATE_UNVERIFIABLE, verdict(result, "showing.decoded=true"))
    }
}
