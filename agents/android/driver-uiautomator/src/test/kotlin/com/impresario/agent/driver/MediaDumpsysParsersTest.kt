package com.impresario.agent.driver

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MediaDumpsysParsersTest {
    @Test
    fun audioFiltersTargetPidAndParsesState() {
        val output = """
              players:
              AudioPlaybackConfiguration piid:23 type:android.media.MediaPlayer u/pid:10235/2675 state:started attr:AudioAttributes: usage=USAGE_MEDIA content=CONTENT_TYPE_MOVIE flags=0x800 tags= bundle=null
              AudioPlaybackConfiguration piid:55 type:android.media.SoundPool u/pid:10018/2120 state:idle attr:AudioAttributes: usage=USAGE_ASSISTANCE_SONIFICATION content=CONTENT_TYPE_SONIFICATION flags=0x800 tags= bundle=null
                ducked player piids:
                muted player piids:
                banned uids:
        """.trimIndent()
        val target = MediaDumpsysParsers.parseAudio(output, setOf(2675))
        assertNotNull(target)
        assertTrue(target!!.hasPlayer)
        assertTrue(target.playing)
        assertEquals(listOf("started"), target.states)
        assertEquals(listOf("USAGE_MEDIA"), target.usages)
        assertEquals(listOf("android.media.MediaPlayer"), target.playerTypes)

        val other = MediaDumpsysParsers.parseAudio(output, setOf(2120))
        assertNotNull(other)
        assertFalse(other!!.playing)
        assertEquals(listOf("idle"), other.states)

        val paused = MediaDumpsysParsers.parseAudio(
            "AudioPlaybackConfiguration piid:7 type:android.media.MediaPlayer u/pid:1/42 state:paused attr:AudioAttributes: usage=USAGE_MEDIA",
            setOf(42),
        )
        assertNotNull(paused)
        assertFalse(paused!!.playing)
        assertEquals(listOf("paused"), paused.states)

        assertNull(MediaDumpsysParsers.parseAudio(output, setOf(9999)))
    }

    @Test
    fun mediaResourcesAttributesCodecsAndDrmSessionsToTargetPid() {
        val output = """
        ResourceManagerService: 0xb2180da0
          Policies:
            SupportsMultipleSecureCodecs: 1
            SupportsSecureWithNonSecureCodec: 1
          Processes:
            Pid: 696
            Pid: 2178
              Client:
                Id: 30
                Name: drm-client
                Resources:
                  drm-session/unspecified:[736964363031]:9223372036854775807
                  drm-session/unspecified:[736964363031]:-1
            Pid: 2675
              Client:
                Id: 2989302784
                Name: OMX.realtek.video.decoder
                Resources:
                  non-secure-codec/video-codec:[]:1
            Pid: 3000
              Client:
                Id: 99
                Name: c2.example.secure.decoder
                Resources:
                  secure-codec/video-codec:[]:1
          Process Pid override:
          Events logs (most recent at top):
            12-30 10:17:16 addResource(pid 2178, clientId 30, resources drm-session/unspecified:[736964363031]:-1 )
        """.trimIndent()

        val nonSecure = MediaDumpsysParsers.parseMediaResources(output, setOf(2675))
        assertNotNull(nonSecure)
        assertEquals(listOf("OMX.realtek.video.decoder"), nonSecure!!.codecs)
        assertEquals(listOf("video-codec"), nonSecure.codecTypes)
        assertEquals(false, nonSecure.secureCodec)

        val drm = MediaDumpsysParsers.parseMediaResources(output, setOf(2178))
        assertNotNull(drm)
        assertTrue(drm!!.codecs.isEmpty())
        assertEquals(1, drm.drmSessions)
        assertNull(drm.secureCodec)

        val secure = MediaDumpsysParsers.parseMediaResources(output, setOf(3000))
        assertNotNull(secure)
        assertEquals(true, secure!!.secureCodec)
        assertEquals(listOf("c2.example.secure.decoder"), secure.codecs)

        assertNull(MediaDumpsysParsers.parseMediaResources(output, setOf(9999)))
    }

    @Test
    fun surfaceFlingerAttributesPackageLayersBufferAndFlags() {
        val output = """
            * Layer 0xa9f48650 (SurfaceView - com.example.tv/com.example.tv.PlayerActivity#0)
                  isSecure=true geomUsesSourceCrop=true geomLayerTransform 0x00000000 (ROT_0 ) 0x05 (SCALE TRANSLATE )
                  geomBufferSize=[0 0 1920 1080] geomContentCrop=[0 0 1920 1080] geomCrop=[0 0 1920 1080]
                  geomLayerBounds=[0.000000 0.000000 1920.000000 1080.000000] shadowRadius=0.000000
                  buffer: slot=1 buffer=0xa9204420
                  isOpaque=false hasProtectedContent=true isColorspaceAgnostic=false
            * Layer 0x12345678 (SurfaceView - com.other.app/com.other.app.PlayerActivity#0)
                  isSecure=true geomUsesSourceCrop=true
                  geomBufferSize=[0 0 1280 720]
                  buffer: slot=1 buffer=0x11111111
                  isOpaque=false hasProtectedContent=true
            * Layer 0x99 (com.example.tv/com.example.tv.PlayerActivity#0)
                  isSecure=false geomUsesSourceCrop=true
                  geomBufferSize=[0 0 1920 1080]
                  buffer: slot=0 buffer=0x22222222
                  isOpaque=false hasProtectedContent=false
        """.trimIndent()
        val target = MediaDumpsysParsers.parseSurfaceFlinger(output, "com.example.tv")
        assertNotNull(target)
        assertTrue(target!!.secure)
        assertTrue(target.protectedContent)
        assertEquals(1920, target.widthPx)
        assertEquals(1080, target.heightPx)
        assertEquals("SurfaceView - com.example.tv/com.example.tv.PlayerActivity#0", target.videoLayer)
        assertEquals(1, target.bufferSlot)
        assertEquals("0xa9204420", target.bufferHandle)
        assertEquals(2, target.layers.size)
        assertFalse(target.layers.any { it.contains("other.app") })

        assertNull(MediaDumpsysParsers.parseSurfaceFlinger(output, "com.absent.app"))

        val clear = MediaDumpsysParsers.parseSurfaceFlinger(
            """
            * Layer 0x1 (SurfaceView - com.example.tv/com.example.tv.PlayerActivity#0)
                  isSecure=false geomUsesSourceCrop=true
                  geomBufferSize=[0 0 1280 720]
                  buffer: slot=0 buffer=0x1
                  isOpaque=false hasProtectedContent=false
            """.trimIndent(),
            "com.example.tv",
        )
        assertNotNull(clear)
        assertFalse(clear!!.secure)
        assertFalse(clear.protectedContent)
        assertEquals(1280, clear.widthPx)
        assertEquals(720, clear.heightPx)
        assertEquals(0, clear.bufferSlot)
        assertEquals("0x1", clear.bufferHandle)
    }
}
