//! Everything in Earmate that does not touch Windows: the connection session, the Device's state,
//! model profiles, Meeting Mode and the app's settings. The Windows app plugs in a Bluetooth
//! [`session::Transport`] and an [`meeting::AudioSystem`].

pub mod device;
pub mod meeting;
pub mod profile;
pub mod session;
pub mod settings;
pub mod widget;

pub use earmate_protocol as protocol;
