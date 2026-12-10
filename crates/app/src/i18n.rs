//! User-facing text in Vietnamese and English. Plain words first; the technical name is shown small.

use earmate_core::settings::Language;

macro_rules! strings {
    ($($key:ident: $vi:expr, $en:expr;)*) => {
        #[allow(dead_code)]
        pub struct Strings { $(pub $key: &'static str,)* }

        pub const VI: Strings = Strings { $($key: $vi,)* };
        pub const EN: Strings = Strings { $($key: $en,)* };

        #[cfg(test)]
        pub fn all(s: &Strings) -> Vec<&'static str> { vec![$(s.$key,)*] }

        /// Every string by its key, for the web UI.
        #[cfg(test)]
        pub fn pairs(s: &Strings) -> Vec<(&'static str, &'static str)> { vec![$((stringify!($key), s.$key),)*] }
    };
}

strings! {
    settings: "Cài đặt", "Settings";
    back: "Quay lại", "Back";
    connected: "Đã kết nối", "Connected";
    not_connected: "Chưa kết nối", "Not connected";
    connecting: "Đang kết nối…", "Connecting…";
    unverified: "Chưa thử nghiệm với model này", "Not tested yet with this model";
    battery: "Pin", "Battery";
    left: "Tai trái", "Left";
    right: "Tai phải", "Right";
    case: "Hộp sạc", "Case";
    left_short: "T", "L";
    right_short: "P", "R";
    headphones: "Tai nghe", "Headphones";
    charging: "đang sạc", "charging";
    how_listen: "Bạn muốn nghe thế nào?", "How do you want to listen?";
    nc: "Chặn tiếng ồn", "Block noise";
    nc_desc: "Yên tĩnh nhất, hợp khi tập trung hoặc đi xe", "Quietest. Good for focus or travel";
    ambient: "Nghe xung quanh", "Hear surroundings";
    ambient_desc: "Vẫn nghe được tiếng người nói và xe cộ", "Still hear people and traffic";
    off: "Tắt", "Off";
    off_desc: "Không xử lý âm thanh, tiết kiệm pin hơn", "No processing. Saves battery";
    choose: "Chọn", "Choose";
    voice_focus: "Ưu tiên giọng nói", "Focus on voices";
    meeting: "Chế độ họp", "Meeting Mode";
    meeting_desc: "Giữ nhạc to và rõ khi bạn họp online. Tự bật khi Zoom, Teams hay Meet dùng mic.",
        "Keeps music loud and clear during online meetings. Turns on when Zoom, Teams or Meet uses a mic.";
    meeting_long: "Khi họp online, Windows thường làm nhạc nhỏ và rè đi. Chế độ họp giữ nhạc to và rõ, rồi tự trả mọi thứ về như cũ khi cuộc họp kết thúc.",
        "During online meetings Windows makes music quiet and muffled. Meeting Mode keeps it loud and clear, then puts everything back when the meeting ends.";
    meeting_active: "Đang hoạt động: có app đang dùng mic, nhạc giữ nguyên", "Active: an app is using a mic, music stays as is";
    meeting_waiting: "Đang chờ: sẽ tự bật khi có cuộc họp", "Waiting: turns on when a meeting starts";
    meeting_off: "Đang tắt", "Off";
    music_label: "Nhạc", "Music";
    music_kept: "Stereo, giữ nguyên âm lượng", "Stereo, full volume";
    music_normal: "Windows xử lý như bình thường", "Windows handles it as usual";
    customize: "Tùy chỉnh", "Customize";
    auto_on: "Tự bật khi có app dùng mic", "Turn on when an app uses a mic";
    auto_on_desc: "Không cần nhớ bật tay trước mỗi cuộc họp", "No need to remember before each meeting";
    keep_volume: "Không giảm âm lượng nhạc", "Don't lower music volume";
    keep_volume_desc: "Tắt tính năng tự giảm 80% âm lượng của Windows", "Turns off Windows lowering other sounds by 80%";
    meeting_mic: "Mic dùng khi họp", "Microphone for meetings";
    meeting_mic_desc: "Dùng mic khác để tai nghe giữ được âm thanh stereo", "Use another mic so the headphones stay in stereo";
    mic_unchanged: "Để Windows tự chọn", "Let Windows choose";
    headset_mic_on: "Dùng mic của tai nghe", "Use the headphones' mic";
    headset_mic_on_desc: "Tắt để nhạc luôn stereo, nhưng app họp sẽ không nghe được bạn qua tai nghe",
        "Turn off to keep music in stereo; meeting apps then can't hear you through the headphones";
    headset_mic_warn: "(nhạc sẽ nhỏ và rè)", "(music gets quiet and muffled)";
    meeting_apps: "Hoạt động với Zoom, Microsoft Teams, Google Meet, Discord và mọi app dùng mic.",
        "Works with Zoom, Microsoft Teams, Google Meet, Discord and any app that uses a mic.";
    sound_settings_fallback: "Không tắt được tự giảm âm lượng? Mở cài đặt Âm thanh", "Volume still drops? Open Sound settings";
    eq: "Chỉnh âm sắc", "Sound tone";
    eq_tech: "Equalizer", "Equalizer";
    eq_off: "Không chỉnh", "Flat";
    eq_bright: "Trong trẻo", "Bright";
    eq_excited: "Sôi động", "Excited";
    eq_mellow: "Êm dịu", "Mellow";
    eq_relaxed: "Thư giãn", "Relaxed";
    eq_vocal: "Rõ giọng hát", "Vocal";
    eq_treble: "Nhiều treble", "Treble boost";
    eq_bass: "Nhiều bass", "Bass boost";
    eq_speech: "Rõ lời nói", "Speech";
    eq_manual: "Của tôi", "Mine";
    band_names: "Bass sâu|Trầm|Trung trầm|Trung|Cao|Rất cao", "Clear Bass|Low|Low-mid|Mid|High|Top";
    dsee: "Làm nhạc nén hay hơn", "Make compressed music richer";
    stc: "Tự dừng nhạc khi bạn nói", "Pause music when you talk";
    adaptive: "Tự chỉnh âm lượng theo tiếng ồn", "Adjust volume to surroundings";
    apo: "Tự tắt khi không dùng", "Turn off when unused";
    apo_never: "Không bao giờ", "Never";
    apo_5: "Sau 5 phút", "After 5 minutes";
    apo_30: "Sau 30 phút", "After 30 minutes";
    apo_60: "Sau 1 giờ", "After 1 hour";
    apo_180: "Sau 3 giờ", "After 3 hours";
    apo_off_ear: "Khi tháo khỏi tai", "When taken off";
    firmware: "Firmware", "Firmware";
    codec: "Codec", "Codec";
    protocol: "Giao thức", "Protocol";
    language: "Ngôn ngữ", "Language";
    appearance: "Giao diện", "Appearance";
    follow_windows: "Theo Windows", "Follow Windows";
    light: "Sáng", "Light";
    dark: "Tối", "Dark";
    start_with_windows: "Mở cùng Windows", "Start with Windows";
    close_to_tray: "Đóng cửa sổ thì thu nhỏ xuống khay", "Closing the window keeps Earmate in the tray";
    auto_connect: "Tự kết nối tai nghe đã ghép đôi", "Connect to paired headphones automatically";
    low_battery: "Báo khi pin dưới 20%", "Alert when battery is below 20%";
    send_model: "Gửi tên model khi gặp lỗi", "Send model name when something fails";
    about: "Mã nguồn mở GPL-3.0 · Không liên kết với Sony. Chữ tự phóng to theo cỡ chữ của Windows.",
        "Open source, GPL-3.0 · Not affiliated with Sony. Text follows the Windows text size.";
    no_device_title: "Chưa thấy tai nghe của bạn", "Can't find your headphones";
    no_device_1: "Lấy tai nghe ra khỏi hộp sạc và đeo vào tai.", "Take the headphones out of the case and put them on.";
    no_device_2: "Nếu chưa ghép đôi: mở Bluetooth của Windows và chọn \"Thêm thiết bị\".", "Not paired yet? Open Windows Bluetooth and choose \"Add device\".";
    no_device_3: "Earmate sẽ tự kết nối ngay khi thấy tai nghe.", "Earmate connects as soon as it sees them.";
    open_bluetooth: "Mở Bluetooth của Windows", "Open Windows Bluetooth";
    retry: "Thử lại", "Try again";
    no_device_note: "Earmate dùng được với tai nghe Sony đời mới. Model chưa có trong danh sách vẫn dùng được, app sẽ ghi \"thử nghiệm\".",
        "Earmate works with recent Sony headphones. Models not on the list still work and are marked \"experimental\".";
    welcome_skip: "Bỏ qua", "Skip";
    welcome_continue: "Tiếp tục", "Continue";
    welcome_start: "Bắt đầu dùng", "Start";
    step: "Bước", "Step";
    welcome1_title: "Chào bạn! Hãy ghép đôi tai nghe với máy tính", "Hi! Let's pair your headphones with this PC";
    welcome1_body: "Mở nắp hộp sạc, nhấn giữ nút trên hộp đến khi đèn nhấp nháy. Sau đó vào Cài đặt Windows, chọn Bluetooth, chọn \"Thêm thiết bị\" rồi chọn tai nghe của bạn.",
        "Open the case and hold its button until the light blinks. Then open Windows Settings, choose Bluetooth, \"Add device\", and pick your headphones.";
    welcome1_hint: "Đã ghép đôi rồi? Bấm \"Tiếp tục\".", "Already paired? Press \"Continue\".";
    welcome2_found: "Đã tìm thấy tai nghe của bạn", "Found your headphones";
    welcome2_searching: "Đang tìm tai nghe…", "Looking for your headphones…";
    welcome2_body: "Từ nay Earmate tự kết nối mỗi khi bạn đeo tai nghe.", "From now on Earmate connects whenever you put them on.";
    welcome3_title: "Bạn có hay họp online không?", "Do you often join online meetings?";
    welcome3_yes: "Có, bật Chế độ họp", "Yes, turn on Meeting Mode";
    welcome3_yes_sub: "Khuyên dùng", "Recommended";
    welcome3_no: "Không, để sau", "No, maybe later";
    welcome3_no_sub: "Bật lại bất cứ lúc nào", "Turn it on any time";
    switch_device: "Đổi tai nghe", "Switch headphones";
    reset: "Đặt lại", "Reset";
    sound_saved_on_device: "Thay đổi được lưu vào tai nghe", "Changes are saved to the headphones";
    version: "Phiên bản", "Version";
    source_code: "Mã nguồn trên GitHub", "Source code on GitHub";
    show_welcome: "Xem lại phần giới thiệu", "Show the welcome again";
    minimize: "Thu nhỏ", "Minimize";
    close: "Đóng", "Close";
    more_menu: "Thêm lựa chọn", "More options";
    hide_to_tray: "Ẩn xuống khay", "Hide to tray";
    listening: "Chế độ nghe", "Listening";
    ambient_level: "Mức nghe xung quanh", "Surroundings level";
    extras: "Tính năng khác", "More features";
    devices: "Thiết bị", "Devices";
    paired: "Đã ghép đôi", "Paired";
    connect: "Kết nối", "Connect";
    search_again: "Tìm lại", "Search again";
    tray_open: "Mở Earmate", "Open Earmate";
    tray_quit: "Thoát", "Quit";
    widget: "Widget pin", "Battery widget";
    widget_desc: "Ô nhỏ hiện pin và chế độ nghe, tự ẩn khi chưa kết nối tai nghe", "A small box with battery and listening mode, hidden while headphones are off";
    widget_where: "Hiện ở đâu", "Show it on";
    widget_desktop: "Màn hình nền", "Desktop";
    widget_taskbar: "Thanh tác vụ", "Taskbar";
    widget_taskbar_fallback: "Không đặt được lên thanh tác vụ (đang ẩn hoặc nằm dọc), nên widget hiện trên màn hình nền.",
        "The taskbar can't hold it right now (hidden or on the side), so the widget is on the desktop.";
    widget_on_top: "Luôn nằm trên", "Always on top";
    widget_compact: "Thu gọn", "Compact";
    widget_hide: "Ẩn widget", "Hide widget";
    widget_meeting_on: "Họp: đang chờ", "Meeting: ready";
    widget_meeting_active: "Họp: đang họp", "Meeting: in a call";
    widget_meeting_off: "Họp: tắt", "Meeting: off";
    widget_change_mode: "Đổi chế độ nghe", "Change listening mode";
    widget_hint: "Bấm đúp để thu gọn, chuột phải để thêm lựa chọn", "Double-click to resize, right-click for options";
    welcome4_title: "Hiện pin tai nghe trên màn hình nền?", "Show headphone battery on the desktop?";
    welcome4_body: "Một ô nhỏ cho biết pin và chế độ nghe mà không cần mở Earmate. Kéo đi đâu cũng được, đổi sang thanh tác vụ trong Cài đặt.",
        "A small box shows battery and listening mode without opening Earmate. Drag it anywhere, or move it to the taskbar in Settings.";
    welcome4_yes: "Có, hiện widget", "Yes, show the widget";
    welcome4_yes_sub: "Bật hoặc tắt trong Cài đặt", "Turn it on or off in Settings";
    welcome4_no: "Không cần", "No thanks";
    welcome4_no_sub: "Bật lại bất cứ lúc nào", "Turn it on any time";
    toast_meeting_title: "Đã bật Chế độ họp", "Meeting Mode is on";
    toast_meeting_body: "Có app đang dùng mic. Nhạc vẫn giữ nguyên âm lượng.", "An app is using a mic. Music keeps its volume.";
    toast_battery_title: "Pin tai nghe yếu", "Headphone battery low";
    toast_battery_body: "Còn {}%. Hãy sạc tai nghe sớm.", "{}% left. Charge them soon.";
}

pub fn get(lang: Language) -> &'static Strings {
    match lang {
        Language::Vietnamese => &VI,
        Language::English => &EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_exists_in_both_languages() {
        for (vi, en) in all(&VI).into_iter().zip(all(&EN)) {
            assert!(!vi.trim().is_empty() && !en.trim().is_empty());
        }
        assert_eq!(VI.band_names.split('|').count(), 6);
        assert_eq!(EN.band_names.split('|').count(), 6);
        assert!(VI.toast_battery_body.contains("{}") && EN.toast_battery_body.contains("{}"));
        let keys: Vec<_> = pairs(&EN).into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, pairs(&VI).into_iter().map(|(k, _)| k).collect::<Vec<_>>());
        assert!(keys.contains(&"meeting") && keys.len() == all(&EN).len());
    }

    /// The web UI reads `ui/src/strings.json`, made from the strings above. Regenerate it with
    /// `EARMATE_WRITE_STRINGS=1 cargo test -p earmate i18n`.
    #[test]
    fn ui_strings_file_is_up_to_date() {
        let table = |s: &Strings| pairs(s).into_iter().map(|(k, v)| (k.to_owned(), serde_json::Value::from(v))).collect();
        let json = serde_json::json!({ "vi": serde_json::Value::Object(table(&VI)), "en": serde_json::Value::Object(table(&EN)) });
        let text = serde_json::to_string_pretty(&json).unwrap() + "\n";
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/src/strings.json");
        if std::env::var_os("EARMATE_WRITE_STRINGS").is_some() {
            std::fs::write(&path, &text).unwrap();
        }
        // Git on Windows may check the file out with CRLF line endings.
        let on_disk = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(on_disk == text, "ui/src/strings.json is stale: run EARMATE_WRITE_STRINGS=1 cargo test -p earmate i18n");
    }
}
