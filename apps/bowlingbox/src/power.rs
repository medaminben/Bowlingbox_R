//! Kiosk: shut the machine down or restart it, from the dialog Esc opens.

use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    ShutDown,
    Restart,
}

impl Power {
    /// The `systemctl` verb. The kiosk service runs as root, so systemd accepts it.
    pub fn systemctl_verb(self) -> &'static str {
        match self {
            Self::ShutDown => "poweroff",
            Self::Restart => "reboot",
        }
    }
}

/// Asks systemd to shut down or reboot; systemd then stops the game like every other service.
pub fn request(power: Power) {
    if let Err(err) = Command::new("systemctl")
        .arg(power.systemctl_verb())
        .spawn()
    {
        eprintln!("power: systemctl {}: {err}", power.systemctl_verb());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shut_down_powers_off_and_restart_reboots() {
        assert_eq!(Power::ShutDown.systemctl_verb(), "poweroff");
        assert_eq!(Power::Restart.systemctl_verb(), "reboot");
    }
}
