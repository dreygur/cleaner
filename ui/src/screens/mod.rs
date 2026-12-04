//! One function per screen, each laying out its `view` struct. Clicks call
//! `Root` methods through `cx.listener` or `root::act`.

mod chrome;
mod confirm;
mod deleting;
mod finished;
pub mod frame;
mod nothing;
mod review;
mod scanning;
mod settings;

pub use chrome::title_bar;
pub use deleting::deleting;
pub use finished::finished;
pub use nothing::nothing;
pub use review::review;
pub use scanning::scanning;
pub use settings::settings;
