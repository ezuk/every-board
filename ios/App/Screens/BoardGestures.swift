import SwiftUI

/// Any number of fingers that move the board, or two on a trackpad.
struct BoardPan: UIGestureRecognizerRepresentable {
    /// Whether they have just come or gone.
    let onHold: (Bool) -> Void
    /// How far they have moved since the last report.
    let onMove: (CGSize) -> Void

    func makeCoordinator(converter: CoordinateSpaceConverter) -> Together { Together() }

    func makeUIGestureRecognizer(context: Context) -> UIPanGestureRecognizer {
        let recognizer = UIPanGestureRecognizer()
        recognizer.allowedScrollTypesMask = .all
        recognizer.delegate = context.coordinator
        return recognizer
    }

    func handleUIGestureRecognizerAction(_ recognizer: UIPanGestureRecognizer, context: Context) {
        recognizer.reportHold(to: onHold)
        let moved = recognizer.translation(in: recognizer.view)
        recognizer.setTranslation(.zero, in: recognizer.view)
        onMove(CGSize(width: moved.x, height: moved.y))
    }
}

/// Two fingers that zoom the board. What is between them is moved by `BoardPan`.
struct BoardPinch: UIGestureRecognizerRepresentable {
    /// Whether they have just come or gone.
    let onHold: (Bool) -> Void
    /// How many times further apart they are than at the last report, and the point between them.
    let onZoom: (CGFloat, CGPoint) -> Void

    func makeCoordinator(converter: CoordinateSpaceConverter) -> Together { Together() }

    func makeUIGestureRecognizer(context: Context) -> UIPinchGestureRecognizer {
        let recognizer = UIPinchGestureRecognizer()
        recognizer.delegate = context.coordinator
        return recognizer
    }

    func handleUIGestureRecognizerAction(_ recognizer: UIPinchGestureRecognizer, context: Context) {
        recognizer.reportHold(to: onHold)
        // After one finger has left, the point between them would jump to the other. Fingers on a
        // trackpad do not count as touches.
        if recognizer.numberOfTouches != 1, recognizer.scale > 0 {
            onZoom(recognizer.scale, context.converter.location(in: .named(TableScreen.space)))
        }
        recognizer.scale = 1
    }
}

extension UIGestureRecognizer {
    fileprivate func reportHold(to onHold: (Bool) -> Void) {
        switch state {
        case .began: onHold(true)
        case .ended, .cancelled, .failed: onHold(false)
        default: break
        }
    }
}

/// Lets a gesture go on together with others.
final class Together: NSObject, UIGestureRecognizerDelegate {
    func gestureRecognizer(
        _ recognizer: UIGestureRecognizer,
        shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer
    ) -> Bool { true }
}
