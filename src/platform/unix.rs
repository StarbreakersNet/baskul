//! Lancement d'une commande de l'utilisateur, commun à macOS et à Linux.

use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

/// Aucun : une variable entre guillemets n'est jamais relue comme du code.
pub const SHELL_SPECIAL: &str = "";

pub fn shell(command: &str) -> Command {
    let mut shell = Command::new("/bin/sh");
    shell.arg("-c").arg(command).process_group(0);
    shell
}

/// Commande lancée par `shell`, avec les programmes qu'elle a lancés.
pub struct ProcessTree(libc::pid_t);

impl ProcessTree {
    pub fn new(child: &Child) -> ProcessTree {
        ProcessTree(child.id() as libc::pid_t)
    }

    /// À appeler avant d'attendre la fin de la commande : son numéro pourrait
    /// ensuite désigner un autre programme.
    pub fn kill(&self) {
        // SAFETY: appel sans pointeur, sur le groupe créé par `shell`.
        unsafe { libc::kill(-self.0, libc::SIGKILL) };
    }
}
