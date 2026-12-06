/// Supported UI languages selectable in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    Vi,
    Ja,
    Ko,
    ZhHans,
    Es,
}

impl Language {
    pub const ALL: [Self; 6] = [
        Self::En,
        Self::Vi,
        Self::Ja,
        Self::Ko,
        Self::ZhHans,
        Self::Es,
    ];

    /// Native language name shown in the Settings picker.
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Vi => "Tiếng Việt",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::ZhHans => "简体中文",
            Self::Es => "Español",
        }
    }

    /// BCP-47 language code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Vi => "vi",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::ZhHans => "zh-Hans",
            Self::Es => "es",
        }
    }

    /// Localized string table for this language.
    pub const fn strings(self) -> &'static Strings {
        match self {
            Self::En => &STRINGS_EN,
            Self::Vi => &STRINGS_VI,
            Self::Ja => &STRINGS_JA,
            Self::Ko => &STRINGS_KO,
            Self::ZhHans => &STRINGS_ZH_HANS,
            Self::Es => &STRINGS_ES,
        }
    }
}

/// Complete localized UI copy.
#[derive(Clone, Copy, Debug)]
pub struct Strings {
    pub easy: &'static str,
    pub medium: &'static str,
    pub hard: &'static str,
    pub dig: &'static str,
    pub flag: &'static str,
    pub settings_title: &'static str,
    pub language_label: &'static str,
    pub theme_label: &'static str,
    pub theme_dark: &'static str,
    pub theme_oled: &'static str,
    pub theme_light: &'static str,
    pub license_label: &'static str,
    pub close: &'static str,
    pub ready_hint: &'static str,
    pub you_win: &'static str,
    pub game_over: &'static str,
    pub play_again: &'static str,
    pub tooltip_new_game: &'static str,
    pub tooltip_settings: &'static str,
    pub tooltip_theme: &'static str,
    pub tooltip_fit: &'static str,
}

const STRINGS_EN: Strings = Strings {
    easy: "Easy",
    medium: "Medium",
    hard: "Hard",
    dig: "Dig",
    flag: "Flag",
    settings_title: "Settings",
    language_label: "Language",
    theme_label: "Theme",
    theme_dark: "Dark",
    theme_oled: "OLED",
    theme_light: "Light",
    license_label: "License: AGPL-3.0",
    close: "Close",
    ready_hint: "Tap to start • Hold to flag • Pinch to zoom",
    you_win: "You Win!",
    game_over: "Game Over",
    play_again: "Play Again",
    tooltip_new_game: "New game",
    tooltip_settings: "Settings",
    tooltip_theme: "Toggle theme",
    tooltip_fit: "Center & reset zoom",
};

const STRINGS_VI: Strings = Strings {
    easy: "Dễ",
    medium: "Trung bình",
    hard: "Khó",
    dig: "Mở ô",
    flag: "Cắm cờ",
    settings_title: "Cài đặt",
    language_label: "Ngôn ngữ",
    theme_label: "Giao diện",
    theme_dark: "Tối",
    theme_oled: "OLED",
    theme_light: "Sáng",
    license_label: "Giấy phép: AGPL-3.0",
    close: "Đóng",
    ready_hint: "Chạm để chơi • Giữ để cắm cờ • Chụm để thu phóng",
    you_win: "Chiến thắng!",
    game_over: "Thua cuộc",
    play_again: "Chơi lại",
    tooltip_new_game: "Ván mới",
    tooltip_settings: "Cài đặt",
    tooltip_theme: "Đổi giao diện",
    tooltip_fit: "Căn giữa bàn cờ",
};

const STRINGS_JA: Strings = Strings {
    easy: "初級",
    medium: "中級",
    hard: "上級",
    dig: "開く",
    flag: "旗",
    settings_title: "設定",
    language_label: "言語",
    theme_label: "テーマ",
    theme_dark: "ダーク",
    theme_oled: "OLED",
    theme_light: "ライト",
    license_label: "ライセンス: AGPL-3.0",
    close: "閉じる",
    ready_hint: "タップで開始 • 長押しで旗 • ピンチで拡大縮小",
    you_win: "クリア！",
    game_over: "ゲームオーバー",
    play_again: "もう一度",
    tooltip_new_game: "新しいゲーム",
    tooltip_settings: "設定",
    tooltip_theme: "テーマ切替",
    tooltip_fit: "中央に戻す",
};

const STRINGS_KO: Strings = Strings {
    easy: "초급",
    medium: "중급",
    hard: "고급",
    dig: "열기",
    flag: "깃발",
    settings_title: "설정",
    language_label: "언어",
    theme_label: "테마",
    theme_dark: "다크",
    theme_oled: "OLED",
    theme_light: "라이트",
    license_label: "라이선스: AGPL-3.0",
    close: "닫기",
    ready_hint: "탭하여 시작 • 길게 눌러 깃발 • 두 손가락 확대/축소",
    you_win: "승리!",
    game_over: "게임 오버",
    play_again: "다시 하기",
    tooltip_new_game: "새 게임",
    tooltip_settings: "설정",
    tooltip_theme: "테마 전환",
    tooltip_fit: "화면 맞춤",
};

const STRINGS_ZH_HANS: Strings = Strings {
    easy: "初级",
    medium: "中级",
    hard: "高级",
    dig: "翻开",
    flag: "插旗",
    settings_title: "设置",
    language_label: "语言",
    theme_label: "主题",
    theme_dark: "深色",
    theme_oled: "OLED 纯黑",
    theme_light: "浅色",
    license_label: "许可证: AGPL-3.0",
    close: "关闭",
    ready_hint: "点击开始 • 长按插旗 • 双指缩放",
    you_win: "胜利！",
    game_over: "游戏结束",
    play_again: "再来一局",
    tooltip_new_game: "新游戏",
    tooltip_settings: "设置",
    tooltip_theme: "切换主题",
    tooltip_fit: "重置视图",
};

const STRINGS_ES: Strings = Strings {
    easy: "Fácil",
    medium: "Medio",
    hard: "Difícil",
    dig: "Cavar",
    flag: "Bandera",
    settings_title: "Ajustes",
    language_label: "Idioma",
    theme_label: "Tema",
    theme_dark: "Oscuro",
    theme_oled: "OLED",
    theme_light: "Claro",
    license_label: "Licencia: AGPL-3.0",
    close: "Cerrar",
    ready_hint: "Toca para empezar • Mantén para bandera • Pellizca zoom",
    you_win: "¡Ganaste!",
    game_over: "Fin del juego",
    play_again: "Jugar otra vez",
    tooltip_new_game: "Nueva partida",
    tooltip_settings: "Ajustes",
    tooltip_theme: "Cambiar tema",
    tooltip_fit: "Centrar tablero",
};

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn all_languages_have_complete_non_empty_strings() {
        let mut codes = HashSet::new();
        let mut names = HashSet::new();

        for lang in Language::ALL {
            assert!(codes.insert(lang.code()), "duplicate code for {lang:?}");
            assert!(
                names.insert(lang.native_name()),
                "duplicate native_name for {lang:?}"
            );

            let s = lang.strings();
            let fields = [
                s.easy,
                s.medium,
                s.hard,
                s.dig,
                s.flag,
                s.settings_title,
                s.language_label,
                s.theme_label,
                s.theme_dark,
                s.theme_oled,
                s.theme_light,
                s.license_label,
                s.close,
                s.ready_hint,
                s.you_win,
                s.game_over,
                s.play_again,
                s.tooltip_new_game,
                s.tooltip_settings,
                s.tooltip_theme,
                s.tooltip_fit,
            ];
            for value in fields {
                assert!(!value.trim().is_empty(), "empty translation in {lang:?}");
            }
        }
    }
}
