# One app icon, drawn in code, used everywhere

The exe, taskbar, tray and MSIX tiles kept showing the first blue "E" square after the window moved to the violet look, because the tray icon was drawn in code while the exe icon and the tiles were separate image files that nobody redrew. The owner chose the mark already used on the README banner and in the title bar for every place the app shows an icon: a violet (`#7b74ff`) rounded square with dark outlined headphones, the tray included (no separate white tray icon).

`crates/app/src/icon.rs` is the only source. The tray draws from it at run time; the files in `crates/app/icons/` and `packaging/Images/` are made from it, and a test fails when they no longer match (`EARMATE_WRITE_ICONS=1 cargo test -p earmate icon` rewrites them). Changing the icon means changing that file, then the banner and the title bar's `Logo` by hand. The icon draws plain headphones, never a Sony product.
