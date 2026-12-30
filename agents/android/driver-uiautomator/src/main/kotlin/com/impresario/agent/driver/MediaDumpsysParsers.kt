package com.impresario.agent.driver

import com.impresario.agent.AudioPlaybackSnapshot
import com.impresario.agent.MediaResourceSnapshot
import com.impresario.agent.SurfaceSnapshot

/**
 * Pure parsers for the system dumps used by the hookless player/DRM probe
 * channels. They live outside `UiAutomatorDriver` so the JVM unit tests can
 * exercise them without Android framework classes.
 *
 * Every parser only attributes state that names the target process/package;
 * another app's player, codec, DRM session or surface is never reported as the
 * target's.
 */
internal object MediaDumpsysParsers {
    private val UID_PID = Regex("""\bu/pid:\d+/(\d+)""")
    private val STATE = Regex("""\bstate:([A-Za-z0-9_-]+)""")
    private val USAGE = Regex("""\busage[:=]([A-Za-z0-9_]+)""")
    private val PLAYER_TYPE = Regex("""\btype:([A-Za-z0-9_.$]+)""")
    private val RESOURCE_TOKEN = Regex(
        """(?:non-secure-codec|secure-codec|video-codec|audio-codec|drm-session|graphic-memory|battery)/[^\s:]+:\[[^\]]*\]:-?\d+""",
    )
    private val DRM_BRACKET = Regex("""\[([^\]]*)\]""")
    private val LAYER_HEADER = Regex("""^\*\s+Layer\s+0x[0-9a-fA-F]+\s+\((.*)\)\s*$""")
    private val BUFFER_SIZE = Regex("""geomBufferSize=\[\s*(-?\d+)\s+(-?\d+)\s+(-?\d+)\s+(-?\d+)\s*]""")
    private val LAYER_BOUNDS = Regex(
        """geomLayerBounds=\[\s*(-?[\d.]+)\s+(-?[\d.]+)\s+(-?[\d.]+)\s+(-?[\d.]+)\s*]""",
    )
    private val BUFFER = Regex("""buffer:\s*slot=(-?\d+)\s+buffer=(\S+)""")

    private val CODEC_PREFIXES = setOf(
        "secure-codec",
        "non-secure-codec",
        "video-codec",
        "audio-codec",
    )

    /**
     * Parses the `players:` entries of `dumpsys audio` (AudioPlaybackConfiguration)
     * and keeps only players owned by one of [pids].
     */
    fun parseAudio(output: String, pids: Set<Int>): AudioPlaybackSnapshot? {
        if (pids.isEmpty() || output.isBlank()) return null
        val states = linkedSetOf<String>()
        val usages = linkedSetOf<String>()
        val types = linkedSetOf<String>()
        var found = false
        for (raw in output.lineSequence()) {
            val line = raw.trim()
            if (!line.startsWith("AudioPlaybackConfiguration ")) continue
            val pid = UID_PID.find(line)?.groupValues?.get(1)?.toIntOrNull() ?: continue
            if (pid !in pids) continue
            found = true
            STATE.find(line)?.groupValues?.get(1)?.lowercase()?.let { states += it }
            USAGE.find(line)?.groupValues?.get(1)?.let { usages += it }
            PLAYER_TYPE.find(line)?.groupValues?.get(1)?.let { types += it }
        }
        if (!found) return null
        return AudioPlaybackSnapshot(
            hasPlayer = true,
            playing = "started" in states,
            states = states.toList(),
            usages = usages.toList(),
            playerTypes = types.toList(),
        )
    }

    /**
     * Parses the `Processes:` section of `dumpsys media.resource_manager` for
     * the target [pids]: codec client names/kinds, secure vs non-secure codec
     * and active DRM session resources.
     */
    fun parseMediaResources(output: String, pids: Set<Int>): MediaResourceSnapshot? {
        if (pids.isEmpty() || output.isBlank()) return null
        var inProcesses = false
        var targetProcessSeen = false
        var currentPid: Int? = null
        var inClient = false
        var clientName: String? = null
        val clientResources = mutableListOf<String>()
        val codecs = linkedSetOf<String>()
        val codecTypes = linkedSetOf<String>()
        val drmSessionKeys = linkedSetOf<String>()
        var anyCodec = false
        var anySecure = false
        var anyNonSecure = false

        fun isTargetPid(): Boolean = currentPid?.let { it in pids } == true

        fun flushClient() {
            if (inClient && isTargetPid()) {
                val codecResources = clientResources.filter { resource ->
                    resource.substringBefore('/') in CODEC_PREFIXES
                }
                if (codecResources.isNotEmpty()) {
                    anyCodec = true
                    clientName?.takeIf { it.isNotBlank() }?.let { codecs += it }
                    for (resource in codecResources) {
                        val kind = resource.substringAfter('/').substringBefore(':')
                        if (kind.isNotBlank()) codecTypes += kind
                        if (resource.startsWith("secure-codec/")) anySecure = true
                        if (resource.startsWith("non-secure-codec/")) anyNonSecure = true
                    }
                }
                for (resource in clientResources) {
                    if (!resource.startsWith("drm-session/")) continue
                    val bracket = DRM_BRACKET.find(resource)?.groupValues?.get(1).orEmpty()
                    val key = if (bracket.isNotBlank()) {
                        bracket
                    } else {
                        "client:${clientName.orEmpty()}"
                    }
                    drmSessionKeys += key
                }
            }
            inClient = false
            clientName = null
            clientResources.clear()
        }

        for (raw in output.lineSequence()) {
            val trimmed = raw.trim()
            if (!inProcesses) {
                if (trimmed == "Processes:") inProcesses = true
                continue
            }
            if (trimmed == "Process Pid override:" || trimmed.startsWith("Events logs")) {
                flushClient()
                currentPid = null
                break
            }
            val pidMatch = Regex("""^Pid:\s*(\d+)\s*$""").matchEntire(trimmed)
            if (pidMatch != null) {
                flushClient()
                currentPid = pidMatch.groupValues[1].toIntOrNull()
                if (isTargetPid()) targetProcessSeen = true
                continue
            }
            if (trimmed == "Client:") {
                flushClient()
                if (isTargetPid()) inClient = true
                continue
            }
            if (!inClient) continue
            when {
                trimmed.startsWith("Name:") -> {
                    clientName = trimmed.removePrefix("Name:").trim().takeIf { it.isNotEmpty() }
                }
                trimmed.startsWith("Resources:") || trimmed.startsWith("Id:") -> Unit
                else -> {
                    val resources = RESOURCE_TOKEN.findAll(trimmed).map { it.value }.toList()
                    if (resources.isNotEmpty()) clientResources += resources
                }
            }
        }
        flushClient()
        if (!targetProcessSeen) return null
        val secureCodec = if (!anyCodec) {
            null
        } else if (anySecure) {
            true
        } else if (anyNonSecure) {
            false
        } else {
            null
        }
        return MediaResourceSnapshot(
            codecs = codecs.toList(),
            codecTypes = codecTypes.toList(),
            secureCodec = secureCodec,
            drmSessions = drmSessionKeys.size,
        )
    }

    /**
     * Parses the layer sections of `dumpsys SurfaceFlinger` and keeps only
     * layers belonging to [packageName]. The preferred video surface is a
     * `SurfaceView`/`TextureView` layer with a bound buffer; its buffer size
     * and connected-ness are reported without guessing about the player.
     */
    fun parseSurfaceFlinger(output: String, packageName: String): SurfaceSnapshot? {
        if (packageName.isBlank() || output.isBlank()) return null
        val blocks = mutableListOf<LayerBlock>()
        var current: LayerBlock? = null
        for (raw in output.lineSequence()) {
            val line = raw.trim()
            val header = LAYER_HEADER.matchEntire(line)
            if (header != null) {
                current = LayerBlock(header.groupValues[1])
                blocks += current
                continue
            }
            current?.accept(line)
        }
        val matching = blocks.filter { it.name.contains(packageName) }
        if (matching.isEmpty()) return null
        val candidates = matching.filter { block ->
            val lower = block.name.lowercase()
            !lower.startsWith("background for -") &&
                !lower.startsWith("bounds for -") &&
                (lower.contains("surfaceview") || lower.contains("textureview"))
        }
        val video = candidates.firstOrNull { it.hasBuffer() } ?: candidates.firstOrNull()
        return SurfaceSnapshot(
            layers = matching.map { it.name },
            videoLayer = video?.name,
            secure = matching.any { it.secure },
            protectedContent = matching.any { it.protectedContent },
            widthPx = video?.width(),
            heightPx = video?.height(),
            bufferSlot = video?.slot(),
            bufferHandle = video?.handle(),
        )
    }

    private class LayerBlock(val name: String) {
        var secure = false
        private var hasProtected = false
        private var bufferWidth = 0
        private var bufferHeight = 0
        private var boundsWidth = 0
        private var boundsHeight = 0
        private var bufferSlotValue = -1
        private var bufferHandleValue: String? = null

        val protectedContent: Boolean get() = hasProtected

        fun accept(line: String) {
            if (line.contains("isSecure=true")) secure = true
            if (line.contains("hasProtectedContent=true")) hasProtected = true
            BUFFER_SIZE.find(line)?.let {
                bufferWidth = it.groupValues[3].toIntOrNull() ?: 0
                bufferHeight = it.groupValues[4].toIntOrNull() ?: 0
            }
            LAYER_BOUNDS.find(line)?.let {
                val left = it.groupValues[1].toDoubleOrNull() ?: 0.0
                val top = it.groupValues[2].toDoubleOrNull() ?: 0.0
                val right = it.groupValues[3].toDoubleOrNull() ?: 0.0
                val bottom = it.groupValues[4].toDoubleOrNull() ?: 0.0
                boundsWidth = (right - left).toInt().coerceAtLeast(0)
                boundsHeight = (bottom - top).toInt().coerceAtLeast(0)
            }
            BUFFER.find(line)?.let {
                bufferSlotValue = it.groupValues[1].toIntOrNull() ?: -1
                bufferHandleValue = it.groupValues[2]
            }
        }

        fun hasBuffer(): Boolean =
            bufferSlotValue >= 0 && bufferHandleValue != null && bufferHandleValue != "0x0"

        fun slot(): Int? = bufferSlotValue.takeIf { it >= 0 }

        fun handle(): String? = bufferHandleValue?.takeIf { it.isNotBlank() && it != "0x0" }

        fun width(): Int? = when {
            bufferWidth > 0 -> bufferWidth
            boundsWidth > 0 -> boundsWidth
            else -> null
        }

        fun height(): Int? = when {
            bufferHeight > 0 -> bufferHeight
            boundsHeight > 0 -> boundsHeight
            else -> null
        }
    }
}
