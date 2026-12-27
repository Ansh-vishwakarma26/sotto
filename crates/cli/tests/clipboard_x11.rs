use std::env;
use std::thread;
use std::time::Duration;

use arboard::Clipboard;
use sotto_cli::clipboard;

const SENTINEL: &str = "sotto-x11-clipboard-smoke-sentinel-7f4c";
const REPLACEMENT: &str = "sotto-x11-clipboard-replacement-9a21";
const EXPIRY: Duration = Duration::from_millis(250);

#[test]
#[ignore = "requires a disposable X11 display; run scripts/clipboard-x11-smoke"]
fn x11_clipboard_helper_smoke() {
    assert_eq!(
        env::var("SOTTO_RUN_CLIPBOARD_X11").as_deref(),
        Ok("1"),
        "set SOTTO_RUN_CLIPBOARD_X11=1 or use scripts/clipboard-x11-smoke"
    );

    let mut native_clipboard = Clipboard::new().expect("open native X11 clipboard");

    clipboard::copy(SENTINEL).expect("clipboard helper reports READY");
    assert_eq!(
        native_clipboard
            .get_text()
            .expect("read sentinel from X11 clipboard"),
        SENTINEL
    );

    native_clipboard
        .set_text(REPLACEMENT)
        .expect("replace clipboard value");
    thread::sleep(EXPIRY + EXPIRY);
    assert_eq!(
        native_clipboard
            .get_text()
            .expect("read replacement from X11 clipboard"),
        REPLACEMENT,
        "helper must not clear a value replaced by another owner"
    );

    clipboard::copy(SENTINEL).expect("second clipboard helper reports READY");
    assert_eq!(
        native_clipboard.get_text().expect("read second sentinel"),
        SENTINEL
    );
    thread::sleep(EXPIRY + EXPIRY);
    let cleared = match native_clipboard.get_text() {
        Ok(text) => text,
        Err(error)
            if {
                let message = error.to_string().to_ascii_lowercase();
                message.contains("contentnotavailable")
                    || message.contains("clipboard contents were not available")
            } =>
        {
            String::new()
        }
        Err(error) => panic!("read cleared X11 clipboard: {error}"),
    };
    assert_eq!(
        cleared, "",
        "unchanged clipboard value should clear after the expiry"
    );
}
