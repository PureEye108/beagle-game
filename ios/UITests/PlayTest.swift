import XCTest

/// Real touches in the simulator: play, turn, leave and come back. Pictures are taken from outside while it runs.
final class PlayTest: XCTestCase {
    func testPlay() {
        let app = XCUIApplication()
        app.launch()
        let pad = UIDevice.current.userInterfaceIdiom == .pad
        let at = { (x: Double, y: Double) in app.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)) }
        sleep(40)                                           // the test computers can be very slow
        at(pad ? 0.6 : 0.636, 0.936).tap(); sleep(8)        // languages
        at(pad ? 0.7 : 0.74, 0.388).tap(); sleep(10)        // Tiếng Việt
        app.terminate(); app.launch(); sleep(40)            // the choice must still be there: the pictures show Vietnamese
        at(pad ? 0.2 : 0.136, 0.936).tap(); sleep(8)        // privacy page
        XCTAssertEqual(app.state, .runningForeground)
    }
}
