# The Taskbar Widget is our own window placed over the taskbar

The owner wanted battery on the taskbar, like the two-row meters some monitoring tools show there. Windows 11 dropped deskbands, the only supported way for an app to add something to the taskbar, and the Windows 11 Widgets board updates too slowly and needs a COM server in the MSIX package. So the Taskbar Widget is a small borderless, topmost window of ours, sized to the taskbar's height and kept just left of the tray, repositioned when the taskbar or screen changes.

This can drift after a Windows update, with an auto-hiding taskbar, or on several screens, so the Desktop Widget stays the default and the Taskbar Widget is opt-in in Settings. When the taskbar cannot be found or placed against, the app falls back to the Desktop Widget instead of drawing in the wrong place. It also hides while a full-screen game, video or presentation runs, as the taskbar does. It never injects into Explorer.
