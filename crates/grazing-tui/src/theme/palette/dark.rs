use super::super::Theme;
use ratatui::style::Color;

pub(super) const fn catppuccin() -> Theme {
    Theme {
        bg: Color::Rgb(24, 24, 37),
        accent_fg: None,
        accent: Color::Rgb(137, 180, 250),
        panel_bg: Color::Rgb(24, 24, 37),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(30, 30, 46),
        selection_bg: Color::Rgb(49, 50, 68),
        surface0: Color::Rgb(49, 50, 68),
        surface1: Color::Rgb(69, 71, 90),
        surface_dim: Color::Rgb(30, 30, 46),
        overlay0: Color::Rgb(108, 112, 134),
        overlay1: Color::Rgb(127, 132, 156),
        text: Color::Rgb(205, 214, 244),
        subtext0: Color::Rgb(166, 173, 200),
        mauve: Color::Rgb(203, 166, 247),
        green: Color::Rgb(166, 227, 161),
        yellow: Color::Rgb(249, 226, 175),
        red: Color::Rgb(243, 139, 168),
        blue: Color::Rgb(137, 180, 250),
        teal: Color::Rgb(148, 226, 213),
        peach: Color::Rgb(250, 179, 135),
    }
}

pub(super) const fn terminal() -> Theme {
    Theme {
        bg: Color::Reset,
        accent_fg: None,
        accent: Color::Blue,
        panel_bg: Color::Reset,
        sidebar_bg: Color::Reset,
        active_row_bg: Color::DarkGray,
        selection_bg: Color::Reset,
        surface0: Color::Reset,
        surface1: Color::DarkGray,
        surface_dim: Color::DarkGray,
        overlay0: Color::Gray,
        overlay1: Color::White,
        text: Color::Reset,
        subtext0: Color::Gray,
        mauve: Color::Gray,
        green: Color::Green,
        yellow: Color::Yellow,
        red: Color::LightRed,
        blue: Color::Blue,
        teal: Color::Cyan,
        peach: Color::Yellow,
    }
}

pub(super) const fn tokyo_night() -> Theme {
    Theme {
        bg: Color::Rgb(26, 27, 38),
        accent_fg: None,
        accent: Color::Rgb(122, 162, 247),
        panel_bg: Color::Rgb(26, 27, 38),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(35, 38, 54),
        selection_bg: Color::Rgb(45, 54, 80),
        surface0: Color::Rgb(36, 40, 59),
        surface1: Color::Rgb(65, 72, 104),
        surface_dim: Color::Rgb(26, 27, 38),
        overlay0: Color::Rgb(86, 95, 137),
        overlay1: Color::Rgb(105, 113, 150),
        text: Color::Rgb(192, 202, 245),
        subtext0: Color::Rgb(169, 177, 214),
        mauve: Color::Rgb(187, 154, 247),
        green: Color::Rgb(158, 206, 106),
        yellow: Color::Rgb(224, 175, 104),
        red: Color::Rgb(247, 118, 142),
        blue: Color::Rgb(122, 162, 247),
        teal: Color::Rgb(125, 207, 255),
        peach: Color::Rgb(255, 158, 100),
    }
}

pub(super) const fn dracula() -> Theme {
    Theme {
        bg: Color::Rgb(40, 42, 54),
        accent_fg: None,
        accent: Color::Rgb(189, 147, 249),
        panel_bg: Color::Rgb(40, 42, 54),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(55, 60, 82),
        selection_bg: Color::Rgb(70, 63, 93),
        surface0: Color::Rgb(68, 71, 90),
        surface1: Color::Rgb(98, 114, 164),
        surface_dim: Color::Rgb(40, 42, 54),
        overlay0: Color::Rgb(98, 114, 164),
        overlay1: Color::Rgb(130, 140, 180),
        text: Color::Rgb(248, 248, 242),
        subtext0: Color::Rgb(210, 210, 220),
        mauve: Color::Rgb(255, 121, 198),
        green: Color::Rgb(80, 250, 123),
        yellow: Color::Rgb(241, 250, 140),
        red: Color::Rgb(255, 85, 85),
        blue: Color::Rgb(139, 233, 253),
        teal: Color::Rgb(139, 233, 253),
        peach: Color::Rgb(255, 184, 108),
    }
}

pub(super) const fn nord() -> Theme {
    Theme {
        bg: Color::Rgb(46, 52, 64),
        accent_fg: None,
        accent: Color::Rgb(136, 192, 208),
        panel_bg: Color::Rgb(46, 52, 64),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(67, 76, 94),
        selection_bg: Color::Rgb(64, 80, 93),
        surface0: Color::Rgb(59, 66, 82),
        surface1: Color::Rgb(67, 76, 94),
        surface_dim: Color::Rgb(46, 52, 64),
        overlay0: Color::Rgb(76, 86, 106),
        overlay1: Color::Rgb(100, 110, 130),
        text: Color::Rgb(236, 239, 244),
        subtext0: Color::Rgb(216, 222, 233),
        mauve: Color::Rgb(180, 142, 173),
        green: Color::Rgb(163, 190, 140),
        yellow: Color::Rgb(235, 203, 139),
        red: Color::Rgb(191, 97, 106),
        blue: Color::Rgb(129, 161, 193),
        teal: Color::Rgb(143, 188, 187),
        peach: Color::Rgb(208, 135, 112),
    }
}

pub(super) const fn gruvbox() -> Theme {
    Theme {
        bg: Color::Rgb(40, 40, 40),
        accent_fg: None,
        accent: Color::Rgb(215, 153, 33),
        panel_bg: Color::Rgb(40, 40, 40),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(50, 49, 48),
        selection_bg: Color::Rgb(75, 63, 39),
        surface0: Color::Rgb(60, 56, 54),
        surface1: Color::Rgb(80, 73, 69),
        surface_dim: Color::Rgb(40, 40, 40),
        overlay0: Color::Rgb(146, 131, 116),
        overlay1: Color::Rgb(168, 153, 132),
        text: Color::Rgb(235, 219, 178),
        subtext0: Color::Rgb(213, 196, 161),
        mauve: Color::Rgb(211, 134, 155),
        green: Color::Rgb(184, 187, 38),
        yellow: Color::Rgb(250, 189, 47),
        red: Color::Rgb(251, 73, 52),
        blue: Color::Rgb(131, 165, 152),
        teal: Color::Rgb(142, 192, 124),
        peach: Color::Rgb(254, 128, 25),
    }
}

pub(super) const fn one_dark() -> Theme {
    Theme {
        bg: Color::Rgb(40, 44, 52),
        accent_fg: None,
        accent: Color::Rgb(97, 175, 239),
        panel_bg: Color::Rgb(40, 44, 52),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(49, 54, 64),
        selection_bg: Color::Rgb(51, 70, 89),
        surface0: Color::Rgb(44, 49, 58),
        surface1: Color::Rgb(62, 68, 81),
        surface_dim: Color::Rgb(40, 44, 52),
        overlay0: Color::Rgb(92, 99, 112),
        overlay1: Color::Rgb(115, 122, 135),
        text: Color::Rgb(171, 178, 191),
        subtext0: Color::Rgb(150, 156, 168),
        mauve: Color::Rgb(198, 120, 221),
        green: Color::Rgb(152, 195, 121),
        yellow: Color::Rgb(229, 192, 123),
        red: Color::Rgb(224, 108, 117),
        blue: Color::Rgb(97, 175, 239),
        teal: Color::Rgb(86, 182, 194),
        peach: Color::Rgb(209, 154, 102),
    }
}

pub(super) const fn solarized() -> Theme {
    Theme {
        bg: Color::Rgb(0, 43, 54),
        accent_fg: None,
        accent: Color::Rgb(38, 139, 210),
        panel_bg: Color::Rgb(0, 43, 54),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(22, 75, 87),
        selection_bg: Color::Rgb(8, 62, 85),
        surface0: Color::Rgb(7, 54, 66),
        surface1: Color::Rgb(88, 110, 117),
        surface_dim: Color::Rgb(0, 43, 54),
        overlay0: Color::Rgb(88, 110, 117),
        overlay1: Color::Rgb(101, 123, 131),
        text: Color::Rgb(147, 161, 161),
        subtext0: Color::Rgb(131, 148, 150),
        mauve: Color::Rgb(211, 54, 130),
        green: Color::Rgb(133, 153, 0),
        yellow: Color::Rgb(181, 137, 0),
        red: Color::Rgb(220, 50, 47),
        blue: Color::Rgb(38, 139, 210),
        teal: Color::Rgb(42, 161, 152),
        peach: Color::Rgb(203, 75, 22),
    }
}

pub(super) const fn kanagawa() -> Theme {
    Theme {
        bg: Color::Rgb(31, 31, 40),
        accent_fg: None,
        accent: Color::Rgb(126, 156, 216),
        panel_bg: Color::Rgb(31, 31, 40),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(54, 54, 70),
        selection_bg: Color::Rgb(50, 56, 75),
        surface0: Color::Rgb(42, 42, 55),
        surface1: Color::Rgb(54, 54, 70),
        surface_dim: Color::Rgb(31, 31, 40),
        overlay0: Color::Rgb(114, 113, 105),
        overlay1: Color::Rgb(135, 134, 125),
        text: Color::Rgb(220, 215, 186),
        subtext0: Color::Rgb(200, 195, 170),
        mauve: Color::Rgb(149, 127, 184),
        green: Color::Rgb(118, 148, 106),
        yellow: Color::Rgb(192, 163, 110),
        red: Color::Rgb(195, 64, 67),
        blue: Color::Rgb(126, 156, 216),
        teal: Color::Rgb(127, 180, 202),
        peach: Color::Rgb(255, 160, 102),
    }
}

pub(super) const fn rose_pine() -> Theme {
    Theme {
        bg: Color::Rgb(25, 23, 36),
        accent_fg: None,
        accent: Color::Rgb(196, 167, 231),
        panel_bg: Color::Rgb(25, 23, 36),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(38, 35, 58),
        selection_bg: Color::Rgb(59, 52, 75),
        surface0: Color::Rgb(31, 29, 46),
        surface1: Color::Rgb(38, 35, 58),
        surface_dim: Color::Rgb(38, 35, 58),
        overlay0: Color::Rgb(110, 106, 134),
        overlay1: Color::Rgb(144, 140, 170),
        text: Color::Rgb(224, 222, 244),
        subtext0: Color::Rgb(200, 197, 220),
        mauve: Color::Rgb(196, 167, 231),
        green: Color::Rgb(49, 116, 143),
        yellow: Color::Rgb(246, 193, 119),
        red: Color::Rgb(235, 111, 146),
        blue: Color::Rgb(49, 116, 143),
        teal: Color::Rgb(156, 207, 216),
        peach: Color::Rgb(234, 154, 151),
    }
}

pub(super) const fn vesper() -> Theme {
    Theme {
        bg: Color::Rgb(26, 26, 26),
        accent_fg: None,
        accent: Color::Rgb(255, 199, 153),
        panel_bg: Color::Rgb(26, 26, 26),
        sidebar_bg: Color::Reset,
        active_row_bg: Color::Rgb(16, 16, 16),
        selection_bg: Color::Rgb(35, 35, 35),
        surface0: Color::Rgb(35, 35, 35),
        surface1: Color::Rgb(40, 40, 40),
        surface_dim: Color::Rgb(16, 16, 16),
        overlay0: Color::Rgb(92, 92, 92),
        overlay1: Color::Rgb(126, 126, 126),
        text: Color::Rgb(255, 255, 255),
        subtext0: Color::Rgb(160, 160, 160),
        mauve: Color::Rgb(255, 209, 168),
        green: Color::Rgb(153, 255, 228),
        yellow: Color::Rgb(255, 199, 153),
        red: Color::Rgb(255, 128, 128),
        blue: Color::Rgb(176, 176, 176),
        teal: Color::Rgb(102, 221, 204),
        peach: Color::Rgb(255, 199, 153),
    }
}
