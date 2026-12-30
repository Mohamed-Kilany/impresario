package com.impresario.agent

import impresario.v1.Impresario.Platform
import impresario.v1.Impresario.Selector
import impresario.v1.Impresario.SelectorStrategy

/** Android display-space rectangle, pixels. */
data class Rect(val left: Int, val top: Int, val right: Int, val bottom: Int) {
    val width: Int get() = right - left
    val height: Int get() = bottom - top
    val centerX: Int get() = (left + right) / 2
    val centerY: Int get() = (top + bottom) / 2
    val area: Long get() = width.toLong() * height.toLong()
    val isEmpty: Boolean get() = width <= 0 || height <= 0

    override fun toString(): String = "[$left,$top][$right,$bottom]"
}

enum class Direction {
    UP, DOWN, LEFT, RIGHT;

    val keyCode: Int
        get() = when (this) {
            UP -> KeyTable.KEYCODE_DPAD_UP
            DOWN -> KeyTable.KEYCODE_DPAD_DOWN
            LEFT -> KeyTable.KEYCODE_DPAD_LEFT
            RIGHT -> KeyTable.KEYCODE_DPAD_RIGHT
        }
}

/** A selector as understood by the Android side (spec 5.3). */
data class SelectorSpec(
    val strategy: SelectorStrategy,
    val value: String,
    val index: Int,
    /** `NODE_REF`: the inspector snapshot revision the node id belongs to. */
    val snapshotRev: Long = 0,
    /** `NODE_REF`: node id within that revision; `0` is an explicit miss. */
    val nodeId: Long = 0,
) {
    /** Human-readable form for error details, e.g. `androidId:com.example:id/ok`. */
    fun describe(): String = if (strategy == SelectorStrategy.NODE_REF) {
        "nodeRef:$snapshotRev:$nodeId"
    } else {
        "${strategyName(strategy)}:$value" + if (index > 0) "#$index" else ""
    }

    companion object {
        private val supported = setOf(
            SelectorStrategy.ANDROID_ID,
            SelectorStrategy.ANDROID_DESC,
            SelectorStrategy.ANDROID_CLASS,
            SelectorStrategy.TEXT,
            SelectorStrategy.TEXT_CONTAINS,
        )

        fun strategyName(strategy: SelectorStrategy): String = when (strategy) {
            SelectorStrategy.ANDROID_ID -> "androidId"
            SelectorStrategy.ANDROID_DESC -> "androidDesc"
            SelectorStrategy.ANDROID_CLASS -> "androidClass"
            SelectorStrategy.TEXT -> "text"
            SelectorStrategy.TEXT_CONTAINS -> "textContains"
            SelectorStrategy.CSS -> "css"
            SelectorStrategy.XPATH -> "xpath"
            SelectorStrategy.ACCESSIBILITY_ID -> "accessibilityId"
            SelectorStrategy.LABEL -> "label"
            SelectorStrategy.LABEL_CONTAINS -> "labelContains"
            SelectorStrategy.PREDICATE -> "predicate"
            SelectorStrategy.IOS_TYPE -> "iosType"
            SelectorStrategy.LOCATOR -> "locator"
            SelectorStrategy.NODE_REF -> "nodeRef"
            else -> "unspecified"
        }

        /**
         * Validates the proto selector for Android platforms.
         * Unspecified enum → PROTOCOL (protocol rule 6); a strategy that does not
         * apply to Android → INVALID_SELECTOR.
         */
        fun from(selector: Selector?): SelectorSpec {
            if (selector == null) {
                throw AgentException.protocol("the command carries no selector")
            }
            val strategy = selector.strategy
            if (strategy == SelectorStrategy.SELECTOR_STRATEGY_UNSPECIFIED) {
                throw AgentException.protocol("the selector strategy is unspecified")
            }
            // NODE_REF is the master's rewrite of a canonical LOCATOR resolved
            // against an Inspector snapshot (INS-R4 native path). It names a
            // cached revision, never DSL text.
            if (strategy == SelectorStrategy.NODE_REF) {
                if (selector.snapshotRev == 0L) {
                    throw AgentException.protocol(
                        "a NODE_REF selector requires a snapshot revision",
                    )
                }
                return SelectorSpec(
                    strategy = strategy,
                    value = "",
                    index = 0,
                    snapshotRev = selector.snapshotRev,
                    nodeId = selector.nodeId,
                )
            }
            if (strategy !in supported) {
                throw AgentException.invalidSelector(
                    "selector strategy '${strategyName(strategy)}' does not apply to android",
                )
            }
            return SelectorSpec(strategy, selector.value, selector.index)
        }
    }
}

/** An opaque driver handle for a matched element (spec 11.3). */
interface ElementHandle

/** Everything the dispatcher needs to know about the display (spec 11.3). */
data class DeviceInfoData(
    val model: String,
    val osName: String,
    val osVersion: String,
    val screenWidthPx: Int,
    val screenHeightPx: Int,
    val pixelRatio: Float,
    val runtime: String,
)

/**
 * Everything that touches UiAutomator lives behind this interface so the
 * dispatcher is JVM-testable with a fake (spec 11.3, verbatim).
 */
interface UiDriver {
    fun find(sel: SelectorSpec, timeoutMs: Long): List<ElementHandle>
    fun count(sel: SelectorSpec): Int
    fun click(e: ElementHandle)
    fun longClick(e: ElementHandle, ms: Long)
    fun setText(e: ElementHandle, text: String)
    fun text(e: ElementHandle): String
    fun clear(e: ElementHandle)
    fun isVisible(e: ElementHandle): Boolean
    fun isEnabled(e: ElementHandle): Boolean
    fun isFocused(e: ElementHandle): Boolean
    fun bounds(e: ElementHandle): Rect
    fun focusedBounds(): Rect?
    fun pressKey(code: Int, repeat: Int, intervalMs: Long)
    fun pressBack()

    /**
     * Dismisses the on-screen keyboard. Returns `true` when no IME window is
     * visible after the attempt (including "it was already hidden"), `false`
     * when the IME is still up. Drivers that cannot observe the IME return
     * `false` rather than claiming success.
     */
    fun hideKeyboard(): Boolean = false

    /**
     * Runs [steps] scroll steps inside `container` (the primary scrollable of
     * the screen when `null`). Returns `false` when no step moved the
     * content - the container already sits at that end - and `true` when it
     * moved or the driver cannot observe movement (docs/DECISIONS.md I-75).
     */
    fun scroll(container: ElementHandle?, dir: Direction, steps: Int): Boolean
    fun swipe(e: ElementHandle?, dir: Direction)
    fun screenshotPng(): ByteArray
    fun launch(appId: String, tv: Boolean)
    fun terminate(appId: String)

    /**
     * Clears the app data of [appId] (`pm clear`); returns `false` when the
     * device refused to clear it (some ROMs deny shell `pm clear`, e.g.
     * Android 16 builds; docs/DECISIONS.md I-82). Callers must treat `false`
     * as a degraded reset, never as success.
     */
    fun clearData(appId: String): Boolean

    fun deviceInfo(): DeviceInfoData
}

/** One media observation, normalized across MediaSession/audio state. */
data class MediaSnapshot(
    /** Idle|Loading|Buffering|Ready|Playing|Paused|Seeking|Ended|Error */
    val state: String? = null,
    val positionSeconds: Double? = null,
    val durationSeconds: Double? = null,
    val rate: Double? = null,
    val volume: Double? = null,
    val muted: Boolean? = null,
    val widthPx: Int? = null,
    val heightPx: Int? = null,
    val audioTrack: String? = null,
    val subtitleTrack: String? = null,
    val source: String? = null,
    val error: String? = null,
    val decoded: Boolean? = null,
    val activeAudio: Boolean? = null,
    /** Evidence source: `app_hook` or `media_session`; null means the latter. */
    val origin: String? = null,
)

/** Decode/source facts from the optional in-app hook's `showing` object. */
data class ShowingSnapshot(
    val decoded: Boolean? = null,
    val source: String? = null,
    val piece: String? = null,
)

/** DRM state from MediaDrm / platform DRM diagnostics. */
data class DrmSnapshot(
    val enabled: Boolean? = null,
    val provider: String? = null,
    val license: String? = null,
    val keyStatus: String? = null,
    val securityLevel: String? = null,
    val hdcp: String? = null,
    /** Evidence source: `app_hook` or `media_drm`; null means the latter. */
    val origin: String? = null,
)

/**
 * App-scoped audio playback state from `dumpsys audio` players, filtered to
 * the target process id. SYSTEM evidence: another app's players are never
 * attributed to the target.
 */
data class AudioPlaybackSnapshot(
    val hasPlayer: Boolean = false,
    val playing: Boolean = false,
    /** Normalized player states (`started`, `paused`, `stopped`, `idle`). */
    val states: List<String> = emptyList(),
    val usages: List<String> = emptyList(),
    val playerTypes: List<String> = emptyList(),
)

/**
 * Codec and DRM resources currently held by the target process in
 * `dumpsys media.resource_manager`. SYSTEM evidence.
 */
data class MediaResourceSnapshot(
    /** Codec client names (e.g. `OMX.realtek.video.decoder`, `c2.android.avc.decoder`). */
    val codecs: List<String> = emptyList(),
    /** Resource codec kinds (e.g. `video-codec`, `audio-codec`). */
    val codecTypes: List<String> = emptyList(),
    /** True when a secure codec is held; false when only non-secure codecs are. */
    val secureCodec: Boolean? = null,
    /** Active `drm-session` resources held by the target process. */
    val drmSessions: Int = 0,
)

/**
 * SurfaceFlinger layers belonging to the target package. [bufferSlot] and
 * [bufferHandle] identify the buffer shown on [videoLayer]; a second sample
 * with a different buffer shows that new frames are being presented.
 * SYSTEM evidence: a changing video-surface buffer is a playback signal, and
 * `secure`/`protectedContent`/secure codecs contribute to protected playback.
 */
data class SurfaceSnapshot(
    val layers: List<String> = emptyList(),
    val videoLayer: String? = null,
    val secure: Boolean = false,
    val protectedContent: Boolean = false,
    val widthPx: Int? = null,
    val heightPx: Int? = null,
    val bufferSlot: Int? = null,
    val bufferHandle: String? = null,
)

/**
 * Optional driver capabilities that only the real UiAutomator driver can
 * provide (they need `UiDevice.executeShellCommand` or the accessibility
 * service). Kept out of [UiDriver] so the spec interface stays exact; the
 * dispatcher degrades gracefully when the implementation does not offer them.
 */
interface DriverExtras {
    /** `input text` fallback for the setText mismatch path (spec 11.4). */
    fun inputText(text: String): Boolean = false

    /** Timed key hold for the TV long-press path (spec 11.4, I-66). */
    fun longPressKey(keyCode: Int, durationMs: Long): Boolean = false

    /** Crash dialog visible or the target process gone (spec 11.4). */
    fun targetCrashed(appId: String): Boolean = false

    /** `app background`: sends the app under test to the background. */
    fun putInBackground(appId: String): Boolean = false

    /** `system notifications`: expands the OS notification shade. */
    fun openNotifications(): Boolean = false

    /** `system settings`: opens the OS settings surface. */
    fun openSettings(): Boolean = false

    /** MediaSession/audio state for a player probe (TASK-3 section 6.2). */
    fun mediaSnapshot(): MediaSnapshot? = null

    /** Optional in-app hook's decode/source facts for a showing probe. */
    fun showingSnapshot(): ShowingSnapshot? = null

    /** Active MediaDrm sessions, when the platform exposes them. */
    fun drmSnapshot(): DrmSnapshot? = null

    /** App-scoped audio playback players from the platform (SYSTEM). */
    fun audioPlaybackSnapshot(): AudioPlaybackSnapshot? = null

    /** Codec/DRM resources held by the target process (SYSTEM). */
    fun mediaResourceSnapshot(): MediaResourceSnapshot? = null

    /** SurfaceFlinger layers and shown video buffer for the target package (SYSTEM). */
    fun surfaceSnapshot(): SurfaceSnapshot? = null

    /**
     * Share of non-uniform pixels in [rect] (0..100), decoded from the same
     * PNG the probe captured. Host-side screenshot analysis is not available
     * in a native agent, so the platform does the decode once here.
     */
    fun regionCoverage(png: ByteArray, rect: Rect): Double? = null
}

/** Handshake options and knobs handed to the dispatcher. */
data class ExecutorOptions(
    val platform: Platform,
    val appId: String,
    val pollIntervalMs: Long = 100,
    val scrollMaxAttempts: Int = 10,
    val focusMaxSteps: Int = 50,
    val clearAppDataOnRestart: Boolean = false,
) {
    val isTv: Boolean get() = platform == Platform.ANDROID_TV

    companion object {
        fun fromHandshake(
            platform: Platform,
            appId: String,
            options: Map<String, String>,
        ): ExecutorOptions {
            fun int(key: String, fallback: Int): Int =
                options[key]?.toIntOrNull()?.takeIf { it > 0 } ?: fallback
            return ExecutorOptions(
                platform = platform,
                appId = appId,
                pollIntervalMs = int("poll_interval_ms", 100).toLong(),
                scrollMaxAttempts = int("scroll_max_attempts", 10),
                focusMaxSteps = int("focus_max_steps", 50),
                clearAppDataOnRestart = options["clear_app_data"]?.toBooleanStrictOrNull() ?: false,
            )
        }
    }
}
