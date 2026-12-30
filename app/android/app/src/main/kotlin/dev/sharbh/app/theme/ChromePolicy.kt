package dev.sharbh.app.theme

/** Minimum left-edge OS back-swipe exclusion margin (`dp`, `design/minimal.md`). */
const val SRX_MOBILE_LEFT_EDGE_OS_EXCLUSION_DP: Int = 24

/** Minimum iOS interactive touch-target size (`pt`, `P-14`). */
const val SRX_MOBILE_IOS_MIN_TOUCH_TARGET_PT: Int = 44

/** Minimum Android interactive touch-target size (`dp`, `P-14`). */
const val SRX_MOBILE_ANDROID_MIN_TOUCH_TARGET_DP: Int = 48

/** Orthogonal resting chrome posture shared across all six Sharbh surfaces. */
enum class SrxChromePosture(val wireKey: String, val label: String) {
    Canvas("canvas", "Canvas"),
    Quiet("quiet", "Quiet"),
    Pinned("pinned", "Pinned"),
    ;

    companion object {
        /** Parses a posture slug strictly while rejecting control and BiDi/format characters. */
        fun parse(raw: String?): SrxChromePosture? {
            if (raw == null) return null
            for (ch in raw) {
                val code = ch.code
                if (code <= 0x1F || code == 0x7F || code in 0x80..0x9F ||
                    code in 0x200B..0x200F ||
                    code in 0x202A..0x202E ||
                    code in 0x2066..0x2069 ||
                    code == 0xFEFF
                ) {
                    return null
                }
            }
            return when (raw.trim().lowercase()) {
                "canvas" -> Canvas
                "quiet" -> Quiet
                "pinned" -> Pinned
                else -> null
            }
        }
    }
}

/** Scroll-collapse chrome projection for Android mobile and tablet surfaces (`design/minimal.md`). */
data class SrxMobileChromeScrollState(
    val posture: SrxChromePosture = SrxChromePosture.Canvas,
    val barsCollapsed: Boolean = true,
    val zone0Active: Boolean = false,
    val repoOverrideRejected: Boolean = false,
) {
    /** Updates chrome posture while rejecting repository-level overrides (`INV-SURF-02`). */
    fun withPosture(next: SrxChromePosture, fromRepoConfig: Boolean = false): SrxMobileChromeScrollState {
        if (fromRepoConfig) {
            return copy(repoOverrideRejected = true)
        }
        return copy(
            posture = next,
            barsCollapsed = (next == SrxChromePosture.Canvas) && !zone0Active,
            repoOverrideRejected = false,
        )
    }

    /** Pins chrome visible whenever an active `Zone-0` signal is present (`VER-SURF-27`). */
    fun withZone0Active(active: Boolean): SrxMobileChromeScrollState =
        copy(
            zone0Active = active,
            barsCollapsed = if (active) false else barsCollapsed,
        )

    /** Applies vertical scroll delta (`dyPx > 0f` scrolls down and collapses under `Canvas`). */
    fun withScrollDelta(dyPx: Float): SrxMobileChromeScrollState {
        if (zone0Active || posture != SrxChromePosture.Canvas) {
            return copy(barsCollapsed = false)
        }
        return when {
            dyPx > 0f -> copy(barsCollapsed = true)
            dyPx < 0f -> copy(barsCollapsed = false)
            else -> this
        }
    }

    companion object {
        /** Rejects reveal drags starting inside the `>= 24 dp` left-edge OS back-swipe zone. */
        fun acceptsRevealDrag(startXDp: Float): Boolean =
            startXDp >= SRX_MOBILE_LEFT_EDGE_OS_EXCLUSION_DP.toFloat()
    }
}
