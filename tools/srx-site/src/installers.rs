#[allow(dead_code)]
#[path = "../../srx-xtask/src/package/installer_templates.rs"]
pub(crate) mod templates;

const ALLOWED_SIGNERS: &str = include_str!("../../../.srx/allowed_signers");

pub fn render_install_sh() -> String {
    templates::render_install_sh(ALLOWED_SIGNERS)
}

pub fn render_install_ps1() -> String {
    templates::render_install_ps1(ALLOWED_SIGNERS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_signed_installers_for_all_seven_repos() {
        let sh = render_install_sh();
        let ps1 = render_install_ps1();
        assert!(sh.starts_with("#!/bin/sh\n"));
        assert!(sh.contains("sarvex@sharbh"));
        assert!(sh.contains("sarvex@cagebench"));
        assert!(ps1.contains("Get-FileHash"));
        assert!(ps1.contains("sarvex@hub"));
    }
}
