import XCTest

/// Real touches in the simulator: play, turn, leave and come back. Pictures are taken from outside while it runs.
final class PlayTest: XCTestCase {
    func testPlay() {
        let app = XCUIApplication()
        app.launch()
        let pad = UIDevice.current.userInterfaceIdiom == .pad
        let at = { (x: Double, y: Double) in app.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)) }
        sleep(14)
        if !pad {
            at(0.257, 0.46).tap(); sleep(4)                 // Winnie
            at(0.14, 0.22).tap(); sleep(5)                  // level 1
            at(0.5, 0.855).press(forDuration: 0.1, thenDragTo: at(0.75, 0.855), withVelocity: .fast, thenHoldForDuration: 2.5); sleep(2)
            XCUIDevice.shared.orientation = .landscapeLeft; sleep(4)
            XCUIDevice.shared.orientation = .portrait; sleep(3)
            app.terminate(); app.launch(); sleep(12)
            at(0.636, 0.936).tap(); sleep(4)                // languages
            at(0.74, 0.388).tap(); sleep(4)                // Tiếng Việt
        } else {
            at(0.3, 0.42).tap(); sleep(4)
            XCUIDevice.shared.orientation = .landscapeLeft; sleep(5)
            XCUIDevice.shared.orientation = .portrait; sleep(4)
        }
        XCUIDevice.shared.press(.home); sleep(3)
        app.activate(); sleep(4)
        app.terminate(); app.launch(); sleep(12)            // the choice must still be there
        at(pad ? 0.2 : 0.136, 0.936).tap(); sleep(5)        // privacy page
        XCTAssertEqual(app.state, .runningForeground)
    }
}
