//! Installer and update hooks.
//!
//! Windows: Velopack. Its installer starts the exe with hook arguments on install, update and
//! uninstall; `hooks()` handles them and exits. There is no update check in the app: a newer
//! `Blattwerk-win-Setup.exe` updates an installed copy.
//!
//! Linux: nothing to do. The Flatpak and the tarball have no update path of their own.

#[cfg(windows)]
pub fn hooks() {
    velopack::VelopackApp::build().run();
}

#[cfg(not(windows))]
pub fn hooks() {}
