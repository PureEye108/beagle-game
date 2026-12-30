"""The privacy policy, one text for the app and for the website (English and Vietnamese)."""
DATE = ("29 December 2026", "29/12/2026")
def body(contact_en, contact_vi):
    return f"""<section lang="en"><h1>Privacy Policy</h1><p class="d">The Beagle Game for iPhone and iPad. Valid from {DATE[0]}.</p>
<p class="big">The game does not collect any data about you. No account, no advertising, no tracking, no purchases.</p>
<h2>What stays on your device</h2><p>The game remembers your stars, the levels you finished, the language you chose and whether the sound is on. This is saved only on your iPhone or iPad. We cannot see it. If you use iCloud or computer backups, Apple may keep it in your own backup.</p>
<h2>What we do not do</h2><ul><li>We do not ask for your name, email, age, location, photos, contacts, camera or microphone.</li><li>The game does not connect to the internet and contains no code from advertising or analytics companies.</li><li>We do not sell or share data, because we do not have any.</li></ul>
<h2>Children</h2><p>The game is suitable for children. It does not collect data from anyone, so it does not collect data from children either. There is no chat, no advertising and no link that leads out of the game.</p>
<h2>Delete everything</h2><p>Delete the game from your device. Your saved progress is deleted with it.</p>
<h2>Apple</h2><p>When you download the game, Apple handles your data under Apple's own privacy policy. Apple may show us general numbers, such as how many people downloaded the game, and crash reports from people who agreed to share them with developers. These do not tell us who you are.</p>
<h2>Changes</h2><p>If a later version of the game works differently, this page is changed first and the new date stands at the top.</p>
<h2>Questions</h2><p>{contact_en}</p></section>
<section lang="vi"><h1>Chính sách quyền riêng tư</h1><p class="d">Game The Beagle Game (Gia Đình Beagle) cho iPhone và iPad. Áp dụng từ {DATE[1]}.</p>
<p class="big">Game không thu thập bất kỳ dữ liệu nào về bạn. Không cần tài khoản, không quảng cáo, không theo dõi, không bán hàng.</p>
<h2>Những gì được lưu trên máy của bạn</h2><p>Game ghi nhớ số sao, các màn đã qua, ngôn ngữ bạn chọn và việc bật hay tắt tiếng. Những thứ này chỉ lưu trên iPhone hoặc iPad của bạn, chúng tôi không xem được. Nếu bạn dùng sao lưu iCloud hoặc sao lưu trên máy tính, Apple có thể giữ chúng trong bản sao lưu của riêng bạn.</p>
<h2>Những gì chúng tôi không làm</h2><ul><li>Không hỏi tên, email, tuổi, vị trí, ảnh, danh bạ, máy ảnh hay micro.</li><li>Game không kết nối internet và không chứa mã của công ty quảng cáo hay thống kê nào.</li><li>Không bán, không chia sẻ dữ liệu, vì chúng tôi không có dữ liệu nào.</li></ul>
<h2>Trẻ em</h2><p>Game phù hợp với trẻ em. Game không thu thập dữ liệu của bất kỳ ai, nên cũng không thu thập dữ liệu của trẻ em. Không có trò chuyện, không quảng cáo, không có liên kết dẫn ra ngoài game.</p>
<h2>Xoá toàn bộ</h2><p>Bạn chỉ cần xoá game khỏi máy. Tiến trình đã lưu sẽ bị xoá theo.</p>
<h2>Apple</h2><p>Khi bạn tải game, Apple xử lý dữ liệu của bạn theo chính sách riêng của Apple. Apple có thể cho chúng tôi xem các con số chung, ví dụ số lượt tải, và báo cáo lỗi của những người đã đồng ý chia sẻ với nhà phát triển. Các thông tin này không cho biết bạn là ai.</p>
<h2>Thay đổi</h2><p>Nếu phiên bản sau hoạt động khác đi, trang này sẽ được sửa trước và ngày mới sẽ ghi ở đầu trang.</p>
<h2>Câu hỏi</h2><p>{contact_vi}</p></section>"""
def lines(lang):
    """The same text for the app itself (see App/PrivacyController.swift)."""
    import html, re
    t = body('Please use the contact on the App Store page of this game ("App Support").', 'Vui lòng dùng liên hệ trên trang App Store của game này (mục "Hỗ trợ ứng dụng").')
    t = re.search(rf'<section lang="{lang}">(.*?)</section>', t, re.S)[1]
    out = []
    for tag, cls, s in re.findall(r'<(h1|h2|p|li)(?: class="(\w+)")?>(.*?)</\1>', t, re.S):
        out.append({"h1": "#", "h2": "##", "li": "-"}.get(tag) or {"big": "!", "d": "~"}.get(cls, "."))
        out[-1] += " " + html.unescape(s)
    return "\n".join(out) + "\n"
if __name__ == "__main__":
    import pathlib, sys
    for l in ["en", "vi"]: pathlib.Path(sys.argv[1], f"Privacy-{l}.txt").write_text(lines(l), "utf-8")
