import UIKit

/// The privacy policy, a text inside the app (Privacy/en.txt and vi.txt).
final class PrivacyController: UIViewController {
    override func viewDidLoad() {
        super.viewDidLoad()
        let vi = Store.vietnamese
        title = vi ? "Quyền riêng tư" : "Privacy"
        navigationItem.rightBarButtonItem = UIBarButtonItem(systemItem: .done, primaryAction: UIAction { [weak self] _ in self?.dismiss(animated: true) })
        let t = UITextView(frame: view.bounds)
        t.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        t.isEditable = false
        t.backgroundColor = .systemBackground
        t.textContainerInset = UIEdgeInsets(top: 12, left: 16, bottom: 32, right: 16)
        t.attributedText = Self.page(vi ? "vi" : "en")
        view.addSubview(t)
        view.backgroundColor = .systemBackground
    }
    /// "# " title, "## " heading, "! " the main sentence, "~ " small, "- " list
    static func page(_ l: String) -> NSAttributedString {
        let out = NSMutableAttributedString()
        guard let u = Bundle.main.url(forResource: "Privacy-" + l, withExtension: "txt"), let s = try? String(contentsOf: u, encoding: .utf8) else { return out }
        for line in s.split(separator: "\n") {
            let p = line.split(separator: " ", maxSplits: 1).map(String.init)
            let styles: [String: (UIFont.TextStyle, CGFloat)] = ["#": (.title1, 0), "##": (.headline, 14), "!": (.title3, 8), "~": (.footnote, 2), "-": (.body, 4), ".": (.body, 4)]
            guard p.count == 2, let (style, space) = styles[p[0]] else { continue }
            let g = NSMutableParagraphStyle()
            g.paragraphSpacingBefore = space
            if p[0] == "-" { g.headIndent = 16 }
            out.append(NSAttributedString(string: (p[0] == "-" ? "•  " : "") + p[1] + "\n", attributes: [.font: UIFont.preferredFont(forTextStyle: style), .foregroundColor: UIColor.label, .paragraphStyle: g]))
        }
        return out
    }
}
