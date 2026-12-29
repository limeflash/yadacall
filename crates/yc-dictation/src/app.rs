/// The program the text goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppKind {
    pub name: String,
    pub id: String,
}

const MESSENGERS: [&str; 25] = [
    "telegram",
    "whatsapp",
    "com.apple.mobilesms",
    "slack",
    "discord",
    "hnc.discord",
    "viber",
    "ru.keepcoder",
    "org.signal",
    "signal-desktop",
    "messenger",
    "archon",
    "teams",
    "teams2",
    "ms-teams",
    "com.vk",
    "vk messenger",
    "element",
    "mattermost",
    "rocketchat",
    "skype",
    "wechat",
    "xinwechat",
    "line",
    "beeper",
];
const EDITORS: [&str; 22] = [
    "com.microsoft.vscode",
    "code",
    "cursor",
    "com.todesktop.230313mzl4w4u92",
    "windsurf",
    "dev.zed",
    "zed",
    "jetbrains",
    "idea64",
    "pycharm64",
    "webstorm64",
    "rustrover64",
    "goland64",
    "clion64",
    "xcode",
    "sublime",
    "devenv",
    "nova",
    "bbedit",
    "macvim",
    "neovide",
    "emacs",
];
const TERMINALS: [&str; 18] = [
    "com.apple.terminal",
    "iterm2",
    "ghostty",
    "kitty",
    "alacritty",
    "wezterm",
    "warp",
    "hyper",
    "windowsterminal",
    "cmd",
    "powershell",
    "pwsh",
    "conhost",
    "mintty",
    "tabby",
    "rio",
    "putty",
    "openconsole",
];

impl AppKind {
    pub fn is_messenger(&self) -> bool {
        self.is_one_of(&MESSENGERS)
    }

    pub fn is_editor(&self) -> bool {
        self.is_one_of(&EDITORS)
    }

    /// A line break would run what was said as a command.
    pub fn is_terminal(&self) -> bool {
        self.is_one_of(&TERMINALS)
    }

    fn is_one_of(&self, known: &[&str]) -> bool {
        let id = self.id.to_lowercase();
        known.iter().any(|name| {
            id == *name
                || (name.contains('.') && id.starts_with(name))
                || id.split(['.', '-', ' ']).any(|part| part == *name)
        })
    }
}
