import Foundation

/// Minimum left-edge OS back-swipe exclusion margin (`pt`, `design/minimal.md`).
public let srxMobileLeftEdgeOsExclusionPt: Int = 24

/// Minimum iOS interactive touch-target size (`pt`, `P-14`).
public let srxMobileIosMinTouchTargetPt: Int = 44

/// Minimum Android interactive touch-target size (`dp`, `P-14`).
public let srxMobileAndroidMinTouchTargetDp: Int = 48

/// Orthogonal resting chrome posture shared across all six Sharbh surfaces.
public enum SrxChromePosture: String, CaseIterable, Sendable, Equatable, Identifiable {
    case canvas
    case quiet
    case pinned

    public var id: String { rawValue }

    public var displayName: String {
        switch self {
        case .canvas: return "Canvas"
        case .quiet: return "Quiet"
        case .pinned: return "Pinned"
        }
    }

    /// Parses a posture slug strictly while rejecting ASCII control and Unicode format/BiDi scalars.
    public static func parse(_ raw: String) -> SrxChromePosture? {
        for scalar in raw.unicodeScalars {
            let v = scalar.value
            if v <= 0x1F || v == 0x7F || (0x80...0x9F).contains(v)
                || (0x200B...0x200F).contains(v)
                || (0x202A...0x202E).contains(v)
                || (0x2066...0x2069).contains(v)
                || v == 0xFEFF
            {
                return nil
            }
        }
        switch raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "canvas": return .canvas
        case "quiet": return .quiet
        case "pinned": return .pinned
        default: return nil
        }
    }
}

/// Scroll-collapse chrome projection for Apple mobile and tablet surfaces (`design/minimal.md`).
public struct SrxMobileChromeScrollState: Sendable, Equatable {
    public var posture: SrxChromePosture
    public var barsCollapsed: Bool
    public var zone0Active: Bool
    public var repoOverrideRejected: Bool

    public init(
        posture: SrxChromePosture = .canvas,
        barsCollapsed: Bool? = nil,
        zone0Active: Bool = false
    ) {
        self.posture = posture
        self.zone0Active = zone0Active
        self.barsCollapsed = barsCollapsed ?? ((posture == .canvas) && !zone0Active)
        self.repoOverrideRejected = false
    }

    /// Updates chrome posture while rejecting repository-level overrides (`INV-SURF-02`).
    @discardableResult
    public mutating func setPosture(_ next: SrxChromePosture, fromRepoConfig: Bool = false) -> Bool {
        if fromRepoConfig {
            repoOverrideRejected = true
            return false
        }
        posture = next
        repoOverrideRejected = false
        barsCollapsed = (next == .canvas) && !zone0Active
        return true
    }

    /// Pins chrome visible whenever an active `Zone-0` signal is present (`VER-SURF-27`).
    public mutating func setZone0Active(_ active: Bool) {
        zone0Active = active
        if active {
            barsCollapsed = false
        }
    }

    /// Applies vertical scroll delta (`dy > 0` scrolls down and collapses under `Canvas`).
    @discardableResult
    public mutating func onScrollDelta(_ dy: Double) -> Bool {
        if zone0Active || posture != .canvas {
            barsCollapsed = false
            return false
        }
        if dy > 0 {
            barsCollapsed = true
        } else if dy < 0 {
            barsCollapsed = false
        }
        return barsCollapsed
    }

    /// Rejects reveal drags starting inside the `>= 24 pt` left-edge OS back-swipe zone.
    public static func acceptsRevealDrag(startXPt: Double) -> Bool {
        startXPt >= Double(srxMobileLeftEdgeOsExclusionPt)
    }
}
