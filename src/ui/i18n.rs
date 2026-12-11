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

/// Complete localized UI copy for both Mobile (Android) and Desktop (Windows, macOS, Linux).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct Strings {
    pub easy: &'static str,
    pub medium: &'static str,
    pub hard: &'static str,
    pub custom: &'static str,
    pub presets_label: &'static str,
    pub cols_label: &'static str,
    pub rows_label: &'static str,
    pub mines_label: &'static str,
    pub apply: &'static str,
    pub best_times_title: &'static str,
    pub new_record: &'static str,
    pub shortcuts_hint: &'static str,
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
    pub ready_hint_mobile: &'static str,
    pub ready_hint_desktop: &'static str,
    pub you_win: &'static str,
    pub game_over: &'static str,
    pub play_again: &'static str,
    pub replay_board: &'static str,
    pub new_game: &'static str,
    pub tooltip_new_game: &'static str,
    pub tooltip_replay_board: &'static str,
    pub tooltip_new_game_btn: &'static str,
    pub tooltip_settings: &'static str,
    pub tooltip_theme: &'static str,
    pub tooltip_fit: &'static str,
}

const STRINGS_EN: Strings = Strings {
    easy: "Easy",
    medium: "Medium",
    hard: "Hard",
    custom: "Custom",
    presets_label: "Quick Presets",
    cols_label: "Columns (9-40)",
    rows_label: "Rows (9-24)",
    mines_label: "Mines",
    apply: "Apply",
    best_times_title: "Best Times",
    new_record: "New Record!",
    shortcuts_hint: "F2 / R: New  •  Shift+R: Replay  •  1-3: Difficulty  •  T: Theme",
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
    ready_hint_mobile: "Tap to start • Hold to flag • Pinch to zoom",
    ready_hint_desktop: "Left: reveal • Right: flag • Middle / L+R: chord • F2: new",
    you_win: "You Win!",
    game_over: "Game Over",
    play_again: "Play Again",
    replay_board: "Replay",
    new_game: "New",
    tooltip_new_game: "New game (F2)",
    tooltip_replay_board: "Replay same board (Shift+R)",
    tooltip_new_game_btn: "New random board (F2)",
    tooltip_settings: "Settings",
    tooltip_theme: "Toggle theme (T)",
    tooltip_fit: "Center & reset zoom",
};

const STRINGS_VI: Strings = Strings {
    easy: "Dễ",
    medium: "Trung bình",
    hard: "Khó",
    custom: "Tùy chỉnh",
    presets_label: "Mẫu có sẵn",
    cols_label: "Số cột (9-40)",
    rows_label: "Số hàng (9-24)",
    mines_label: "Số mìn",
    apply: "Áp dụng",
    best_times_title: "Kỷ lục thời gian",
    new_record: "Kỷ lục mới!",
    shortcuts_hint: "F2 / R: Chơi mới  •  Shift+R: Chơi lại  •  1-3: Độ khó  •  T: Giao diện",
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
    ready_hint_mobile: "Chạm để chơi • Giữ để cắm cờ • Chụm để thu phóng",
    ready_hint_desktop: "Chuột trái: mở • Chuột phải: cắm cờ • Giữa / Trái+Phải: mở nhanh",
    you_win: "Chiến thắng!",
    game_over: "Thua cuộc",
    play_again: "Chơi lại",
    replay_board: "Chơi lại",
    new_game: "Chơi mới",
    tooltip_new_game: "Ván mới (F2)",
    tooltip_replay_board: "Chơi lại màn vừa chơi (Shift+R)",
    tooltip_new_game_btn: "Ván mới ngẫu nhiên (F2)",
    tooltip_settings: "Cài đặt",
    tooltip_theme: "Đổi giao diện (T)",
    tooltip_fit: "Căn giữa & đặt lại thu phóng",
};

const STRINGS_JA: Strings = Strings {
    easy: "初級",
    medium: "中級",
    hard: "上級",
    custom: "カスタム",
    presets_label: "プリセット",
    cols_label: "列数 (9-40)",
    rows_label: "行数 (9-24)",
    mines_label: "地雷数",
    apply: "適用",
    best_times_title: "ベストタイム",
    new_record: "新記録！",
    shortcuts_hint: "F2 / R: 新規  •  Shift+R: リトライ  •  1-3: 難易度  •  T: テーマ",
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
    ready_hint_mobile: "タップで開始 • 長押しで旗 • ピンチで拡大縮小",
    ready_hint_desktop: "左: 開く • 右: 旗 • 中 / 左右同時: 周囲を開く • F2: 新規",
    you_win: "クリア！",
    game_over: "ゲームオーバー",
    play_again: "もう一度",
    replay_board: "リトライ",
    new_game: "新規",
    tooltip_new_game: "新しいゲーム (F2)",
    tooltip_replay_board: "同じ盤面をやり直す (Shift+R)",
    tooltip_new_game_btn: "新しい盤面 (F2)",
    tooltip_settings: "設定",
    tooltip_theme: "テーマ切替 (T)",
    tooltip_fit: "中央に戻す",
};

const STRINGS_KO: Strings = Strings {
    easy: "초급",
    medium: "중급",
    hard: "고급",
    custom: "사용자 지정",
    presets_label: "추천 프리셋",
    cols_label: "열 (9-40)",
    rows_label: "행 (9-24)",
    mines_label: "지뢰 수",
    apply: "적용",
    best_times_title: "최고 기록",
    new_record: "신기록!",
    shortcuts_hint: "F2 / R: 새 게임  •  Shift+R: 다시 도전  •  1-3: 난이도  •  T: 테마",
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
    ready_hint_mobile: "탭하여 시작 • 길게 눌러 깃발 • 두 손가락 확대/축소",
    ready_hint_desktop: "좌클릭: 열기 • 우클릭: 깃발 • 휠/양쪽 클릭: 주변 열기",
    you_win: "승리!",
    game_over: "게임 오버",
    play_again: "다시 하기",
    replay_board: "다시 도전",
    new_game: "새 게임",
    tooltip_new_game: "새 게임 (F2)",
    tooltip_replay_board: "같은 판 다시 하기 (Shift+R)",
    tooltip_new_game_btn: "새 무작위 판 (F2)",
    tooltip_settings: "설정",
    tooltip_theme: "테마 전환 (T)",
    tooltip_fit: "화면 맞춤",
};

const STRINGS_ZH_HANS: Strings = Strings {
    easy: "初级",
    medium: "中级",
    hard: "高级",
    custom: "自定义",
    presets_label: "推荐预设",
    cols_label: "列数 (9-40)",
    rows_label: "行数 (9-24)",
    mines_label: "地雷数",
    apply: "应用",
    best_times_title: "最佳成绩",
    new_record: "新纪录！",
    shortcuts_hint: "F2 / R: 新局  •  Shift+R: 重玩本局  •  1-3: 难度  •  T: 主题",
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
    ready_hint_mobile: "点击开始 • 长按插旗 • 双指缩放",
    ready_hint_desktop: "左键: 翻开 • 右键: 插旗 • 中键/左右键同按: 快速展开",
    you_win: "胜利！",
    game_over: "游戏结束",
    play_again: "再来一局",
    replay_board: "重玩本局",
    new_game: "新局",
    tooltip_new_game: "新游戏 (F2)",
    tooltip_replay_board: "重玩同一局 (Shift+R)",
    tooltip_new_game_btn: "开始新随机局 (F2)",
    tooltip_settings: "设置",
    tooltip_theme: "切换主题 (T)",
    tooltip_fit: "重置视图",
};

const STRINGS_ES: Strings = Strings {
    easy: "Fácil",
    medium: "Medio",
    hard: "Difícil",
    custom: "Personalizado",
    presets_label: "Preajustes",
    cols_label: "Columnas (9-40)",
    rows_label: "Filas (9-24)",
    mines_label: "Minas",
    apply: "Aplicar",
    best_times_title: "Mejores tiempos",
    new_record: "¡Nuevo récord!",
    shortcuts_hint: "F2 / R: Nuevo  •  Shift+R: Reintentar  •  1-3: Dificultad  •  T: Tema",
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
    ready_hint_mobile: "Toca para empezar • Mantén para bandera • Pellizca zoom",
    ready_hint_desktop: "Izq: abrir • Der: bandera • Medio / Izq+Der: despejar • F2: nuevo",
    you_win: "¡Ganaste!",
    game_over: "Fin del juego",
    play_again: "Jugar otra vez",
    replay_board: "Reintentar",
    new_game: "Nuevo",
    tooltip_new_game: "Nueva partida (F2)",
    tooltip_replay_board: "Repetir el mismo tablero (Shift+R)",
    tooltip_new_game_btn: "Nuevo tablero (F2)",
    tooltip_settings: "Ajustes",
    tooltip_theme: "Cambiar tema (T)",
    tooltip_fit: "Restablecer zoom",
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
                s.custom,
                s.presets_label,
                s.cols_label,
                s.rows_label,
                s.mines_label,
                s.apply,
                s.best_times_title,
                s.new_record,
                s.shortcuts_hint,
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
                s.ready_hint_mobile,
                s.ready_hint_desktop,
                s.you_win,
                s.game_over,
                s.play_again,
                s.replay_board,
                s.new_game,
                s.tooltip_new_game,
                s.tooltip_replay_board,
                s.tooltip_new_game_btn,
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
