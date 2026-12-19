use crate::model::{Theme, ThemeFilter};
use crate::theme::Palette;
use egui::Color32;

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub(crate) struct ThemeMeta {
    pub label: &'static str,
    pub light: bool,
    pub palette: Palette,
}

#[rustfmt::skip]
pub(crate) const THEMES: [ThemeMeta; 124] = [
    ThemeMeta {
        label: "Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF2EDE4), surface: rgb(0xFAF7F0), ink: rgb(0x1E1C18), ink_muted: rgb(0x6B6558), line: rgb(0xD8D0C2),
            accent: rgb(0xC94518), on_accent: rgb(0xFFF9F0), rest: rgb(0x586B54), on_rest: rgb(0xF7F5EE), danger: rgb(0x9B2C1F),
        },
    },
    ThemeMeta {
        label: "Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x171512), surface: rgb(0x211E19), ink: rgb(0xF2ECDF), ink_muted: rgb(0xA79E8E), line: rgb(0x35302A),
            accent: rgb(0xE26A36), on_accent: rgb(0x171512), rest: rgb(0x8FA487), on_rest: rgb(0x171512), danger: rgb(0xF08578),
        },
    },
    ThemeMeta {
        label: "Midnight",
        light: false,
        palette: Palette {
            bg: rgb(0x1D1E21), surface: rgb(0x17181B), ink: rgb(0xDEDFE1), ink_muted: rgb(0x8C8F95), line: rgb(0x2C2D31),
            accent: rgb(0x1A91C8), on_accent: rgb(0x171512), rest: rgb(0x9FD38A), on_rest: rgb(0x171512), danger: rgb(0xFF6B6B),
        },
    },
    ThemeMeta {
        label: "Graphite",
        light: false,
        palette: Palette {
            bg: rgb(0x1E1E1E), surface: rgb(0x252526), ink: rgb(0xE8E8E8), ink_muted: rgb(0x959598), line: rgb(0x343436),
            accent: rgb(0xF0A040), on_accent: rgb(0x171512), rest: rgb(0xA9C97C), on_rest: rgb(0x171512), danger: rgb(0xFF6B6B),
        },
    },
    ThemeMeta {
        label: "Lagoon",
        light: false,
        palette: Palette {
            bg: rgb(0x111B1D), surface: rgb(0x162225), ink: rgb(0xE2ECEC), ink_muted: rgb(0x869C9E), line: rgb(0x253539),
            accent: rgb(0x3ED0C8), on_accent: rgb(0x171512), rest: rgb(0xC3E88D), on_rest: rgb(0x171512), danger: rgb(0xFF6B6B),
        },
    },
    ThemeMeta {
        label: "Navy",
        light: false,
        palette: Palette {
            bg: rgb(0x101626), surface: rgb(0x151C30), ink: rgb(0xE3E8F4), ink_muted: rgb(0x8A94B0), line: rgb(0x252F4A),
            accent: rgb(0x7AA2FF), on_accent: rgb(0x171512), rest: rgb(0xA6DA95), on_rest: rgb(0x171512), danger: rgb(0xFF6B6B),
        },
    },
    ThemeMeta {
        label: "Catppuccin Mocha",
        light: false,
        palette: Palette {
            bg: rgb(0x181825), surface: rgb(0x1E1E2E), ink: rgb(0xCDD6F4), ink_muted: rgb(0x9399B2), line: rgb(0x313244),
            accent: rgb(0xCBA6F7), on_accent: rgb(0x171512), rest: rgb(0xA6E3A1), on_rest: rgb(0x171512), danger: rgb(0xF38BA8),
        },
    },
    ThemeMeta {
        label: "Tokyo Night",
        light: false,
        palette: Palette {
            bg: rgb(0x16161E), surface: rgb(0x1A1B26), ink: rgb(0xC0CAF5), ink_muted: rgb(0x7D829F), line: rgb(0x292E42),
            accent: rgb(0x7AA2F7), on_accent: rgb(0x171512), rest: rgb(0x9ECE6A), on_rest: rgb(0x171512), danger: rgb(0xF7768E),
        },
    },
    ThemeMeta {
        label: "Gruvbox",
        light: false,
        palette: Palette {
            bg: rgb(0x1D2021), surface: rgb(0x282828), ink: rgb(0xEBDBB2), ink_muted: rgb(0xA89984), line: rgb(0x3C3836),
            accent: rgb(0xD79921), on_accent: rgb(0x171512), rest: rgb(0xB8BB26), on_rest: rgb(0x171512), danger: rgb(0xFA553E),
        },
    },
    ThemeMeta {
        label: "Dracula",
        light: false,
        palette: Palette {
            bg: rgb(0x21222C), surface: rgb(0x282A36), ink: rgb(0xF8F8F2), ink_muted: rgb(0x9EA2BD), line: rgb(0x343746),
            accent: rgb(0xBD93F9), on_accent: rgb(0x171512), rest: rgb(0xF1FA8C), on_rest: rgb(0x171512), danger: rgb(0xFF5555),
        },
    },
    ThemeMeta {
        label: "Nord",
        light: false,
        palette: Palette {
            bg: rgb(0x272C36), surface: rgb(0x2E3440), ink: rgb(0xECEFF4), ink_muted: rgb(0x9AA3B5), line: rgb(0x3B4252),
            accent: rgb(0x88C0D0), on_accent: rgb(0x171512), rest: rgb(0xA3BE8C), on_rest: rgb(0x171512), danger: rgb(0xCC8A92),
        },
    },
    ThemeMeta {
        label: "One Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x21252B), surface: rgb(0x282C34), ink: rgb(0xD7DAE0), ink_muted: rgb(0x8D939E), line: rgb(0x3A3F4B),
            accent: rgb(0x61AFEF), on_accent: rgb(0x171512), rest: rgb(0x98C379), on_rest: rgb(0x171512), danger: rgb(0xE07079),
        },
    },
    ThemeMeta {
        label: "Everforest",
        light: false,
        palette: Palette {
            bg: rgb(0x232A2E), surface: rgb(0x2D353B), ink: rgb(0xE9E2D1), ink_muted: rgb(0x9DA9A0), line: rgb(0x3D484D),
            accent: rgb(0xA7C080), on_accent: rgb(0x171512), rest: rgb(0xA8C182), on_rest: rgb(0x171512), danger: rgb(0xE67E80),
        },
    },
    ThemeMeta {
        label: "Kanagawa",
        light: false,
        palette: Palette {
            bg: rgb(0x16161D), surface: rgb(0x1F1F28), ink: rgb(0xDCD7BA), ink_muted: rgb(0x938F7F), line: rgb(0x2A2A37),
            accent: rgb(0x7E9CD8), on_accent: rgb(0x171512), rest: rgb(0x98BB6C), on_rest: rgb(0x171512), danger: rgb(0xE5574E),
        },
    },
    ThemeMeta {
        label: "Rosé Pine",
        light: false,
        palette: Palette {
            bg: rgb(0x16141F), surface: rgb(0x191724), ink: rgb(0xE0DEF4), ink_muted: rgb(0x908CAA), line: rgb(0x26233A),
            accent: rgb(0xC4A7E7), on_accent: rgb(0x171512), rest: rgb(0xF6C177), on_rest: rgb(0x171512), danger: rgb(0xEB6F92),
        },
    },
    ThemeMeta {
        label: "Solarized Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x00222B), surface: rgb(0x002B36), ink: rgb(0xCDD3D1), ink_muted: rgb(0x7D9095), line: rgb(0x073642),
            accent: rgb(0x268BD2), on_accent: rgb(0x171512), rest: rgb(0x2AA198), on_rest: rgb(0x171512), danger: rgb(0xD66E6B),
        },
    },
    ThemeMeta {
        label: "Night Owl",
        light: false,
        palette: Palette {
            bg: rgb(0x010E1A), surface: rgb(0x011627), ink: rgb(0xD6DEEB), ink_muted: rgb(0x7F97AB), line: rgb(0x0B2942),
            accent: rgb(0x82AAFF), on_accent: rgb(0x171512), rest: rgb(0xECC48D), on_rest: rgb(0x171512), danger: rgb(0xEF5350),
        },
    },
    ThemeMeta {
        label: "Catppuccin Frappé",
        light: false,
        palette: Palette {
            bg: rgb(0x292C3C), surface: rgb(0x303446), ink: rgb(0xDAE0F6), ink_muted: rgb(0xA5ADCE), line: rgb(0x414559),
            accent: rgb(0xCA9EE6), on_accent: rgb(0x171512), rest: rgb(0xA6D189), on_rest: rgb(0x171512), danger: rgb(0xE78284),
        },
    },
    ThemeMeta {
        label: "Catppuccin Macchiato",
        light: false,
        palette: Palette {
            bg: rgb(0x1E2030), surface: rgb(0x24273A), ink: rgb(0xCAD3F5), ink_muted: rgb(0xA5ADCB), line: rgb(0x363A4F),
            accent: rgb(0xC6A0F6), on_accent: rgb(0x171512), rest: rgb(0xA6DA95), on_rest: rgb(0x171512), danger: rgb(0xED8796),
        },
    },
    ThemeMeta {
        label: "Monokai",
        light: false,
        palette: Palette {
            bg: rgb(0x1E1F1C), surface: rgb(0x272822), ink: rgb(0xF8F8F2), ink_muted: rgb(0xA59F85), line: rgb(0x3E3D32),
            accent: rgb(0xF92672), on_accent: rgb(0x171512), rest: rgb(0xE6DB74), on_rest: rgb(0x171512), danger: rgb(0xF94A88),
        },
    },
    ThemeMeta {
        label: "Material Palenight",
        light: false,
        palette: Palette {
            bg: rgb(0x222533), surface: rgb(0x292D3E), ink: rgb(0xD4D9E0), ink_muted: rgb(0x8B92BB), line: rgb(0x32374D),
            accent: rgb(0xC792EA), on_accent: rgb(0x171512), rest: rgb(0xC3E88D), on_rest: rgb(0x171512), danger: rgb(0xFC5C77),
        },
    },
    ThemeMeta {
        label: "Ayu Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x0B0E14), surface: rgb(0x0D1017), ink: rgb(0xC1BFB8), ink_muted: rgb(0x797F89), line: rgb(0x1B1F29),
            accent: rgb(0xE6B450), on_accent: rgb(0x171512), rest: rgb(0xAAD94C), on_rest: rgb(0x171512), danger: rgb(0xD95757),
        },
    },
    ThemeMeta {
        label: "Ayu Mirage",
        light: false,
        palette: Palette {
            bg: rgb(0x1F2430), surface: rgb(0x242936), ink: rgb(0xD4D2CA), ink_muted: rgb(0x8A9199), line: rgb(0x2D3343),
            accent: rgb(0xFFCC66), on_accent: rgb(0x171512), rest: rgb(0xD5FF80), on_rest: rgb(0x171512), danger: rgb(0xF28779),
        },
    },
    ThemeMeta {
        label: "Rosé Pine Moon",
        light: false,
        palette: Palette {
            bg: rgb(0x1F1D30), surface: rgb(0x232136), ink: rgb(0xE0DEF4), ink_muted: rgb(0x908CAA), line: rgb(0x393552),
            accent: rgb(0xC4A7E7), on_accent: rgb(0x171512), rest: rgb(0xF6C177), on_rest: rgb(0x171512), danger: rgb(0xEB6F92),
        },
    },
    ThemeMeta {
        label: "Tokyo Night Storm",
        light: false,
        palette: Palette {
            bg: rgb(0x1F2335), surface: rgb(0x24283B), ink: rgb(0xC6CFF5), ink_muted: rgb(0x898EAC), line: rgb(0x292E42),
            accent: rgb(0x7AA2F7), on_accent: rgb(0x171512), rest: rgb(0x9ECE6A), on_rest: rgb(0x171512), danger: rgb(0xF7768E),
        },
    },
    ThemeMeta {
        label: "Kanagawa Dragon",
        light: false,
        palette: Palette {
            bg: rgb(0x12120F), surface: rgb(0x181616), ink: rgb(0xC5C9C5), ink_muted: rgb(0xA6A69C), line: rgb(0x282727),
            accent: rgb(0x8BA4B0), on_accent: rgb(0x171512), rest: rgb(0x8A9A7B), on_rest: rgb(0x171512), danger: rgb(0xC4746E),
        },
    },
    ThemeMeta {
        label: "Nightfox",
        light: false,
        palette: Palette {
            bg: rgb(0x131A24), surface: rgb(0x192330), ink: rgb(0xCDCECF), ink_muted: rgb(0x8D9CAD), line: rgb(0x29394F),
            accent: rgb(0x719CD6), on_accent: rgb(0x171512), rest: rgb(0x81B29A), on_rest: rgb(0x171512), danger: rgb(0xCA6C83),
        },
    },
    ThemeMeta {
        label: "Flexoki Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x100F0F), surface: rgb(0x1C1B1A), ink: rgb(0xCECDC3), ink_muted: rgb(0x878580), line: rgb(0x282726),
            accent: rgb(0xDA702C), on_accent: rgb(0x171512), rest: rgb(0x3AA99F), on_rest: rgb(0x171512), danger: rgb(0xD16054),
        },
    },
    ThemeMeta {
        label: "GitHub Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x010409), surface: rgb(0x0D1117), ink: rgb(0xE6EDF3), ink_muted: rgb(0x8D96A0), line: rgb(0x30363D),
            accent: rgb(0x2F81F7), on_accent: rgb(0x171512), rest: rgb(0xA5D6FF), on_rest: rgb(0x171512), danger: rgb(0xF85149),
        },
    },
    ThemeMeta {
        label: "GitHub Dark Dimmed",
        light: false,
        palette: Palette {
            bg: rgb(0x1C2128), surface: rgb(0x22272E), ink: rgb(0xC7D0D7), ink_muted: rgb(0x828E9B), line: rgb(0x3B434C),
            accent: rgb(0x539BF5), on_accent: rgb(0x171512), rest: rgb(0x96D0FF), on_rest: rgb(0x171512), danger: rgb(0xE06862),
        },
    },
    ThemeMeta {
        label: "Zenburn",
        light: false,
        palette: Palette {
            bg: rgb(0x383838), surface: rgb(0x3F3F3F), ink: rgb(0xF1F0E6), ink_muted: rgb(0x9FAFAF), line: rgb(0x4F4F4F),
            accent: rgb(0x8CD0D3), on_accent: rgb(0x171512), rest: rgb(0xD09D9C), on_rest: rgb(0x171512), danger: rgb(0xD09D9C),
        },
    },
    ThemeMeta {
        label: "Tomorrow Night",
        light: false,
        palette: Palette {
            bg: rgb(0x161719), surface: rgb(0x1D1F21), ink: rgb(0xC7CAC8), ink_muted: rgb(0x969896), line: rgb(0x282A2E),
            accent: rgb(0x81A2BE), on_accent: rgb(0x171512), rest: rgb(0xB5BD68), on_rest: rgb(0x171512), danger: rgb(0xCC6868),
        },
    },
    ThemeMeta {
        label: "Oceanic Next",
        light: false,
        palette: Palette {
            bg: rgb(0x16232A), surface: rgb(0x1B2B34), ink: rgb(0xD8DEE9), ink_muted: rgb(0xA7ADBA), line: rgb(0x343D46),
            accent: rgb(0x6699CC), on_accent: rgb(0x171512), rest: rgb(0x99C794), on_rest: rgb(0x171512), danger: rgb(0xEC626A),
        },
    },
    ThemeMeta {
        label: "Horizon",
        light: false,
        palette: Palette {
            bg: rgb(0x16161C), surface: rgb(0x1C1E26), ink: rgb(0xD5D8DA), ink_muted: rgb(0x9093AD), line: rgb(0x2E303E),
            accent: rgb(0xE95678), on_accent: rgb(0x171512), rest: rgb(0xFAB795), on_rest: rgb(0x171512), danger: rgb(0xF43E5C),
        },
    },
    ThemeMeta {
        label: "Cobalt2",
        light: false,
        palette: Palette {
            bg: rgb(0x15232D), surface: rgb(0x193549), ink: rgb(0xFFFFFF), ink_muted: rgb(0x9FB3C8), line: rgb(0x0D3A58),
            accent: rgb(0xFFC600), on_accent: rgb(0x171512), rest: rgb(0xA5FF90), on_rest: rgb(0x171512), danger: rgb(0xFF638C),
        },
    },
    ThemeMeta {
        label: "Synthwave '84",
        light: false,
        palette: Palette {
            bg: rgb(0x1E1A2A), surface: rgb(0x262335), ink: rgb(0xF0EFF1), ink_muted: rgb(0x848BBD), line: rgb(0x34294F),
            accent: rgb(0xFF7EDB), on_accent: rgb(0x171512), rest: rgb(0xFF8B39), on_rest: rgb(0x171512), danger: rgb(0xFE4551),
        },
    },
    ThemeMeta {
        label: "Moonlight",
        light: false,
        palette: Palette {
            bg: rgb(0x1E2030), surface: rgb(0x222436), ink: rgb(0xC8D3F5), ink_muted: rgb(0x828BB8), line: rgb(0x2F334D),
            accent: rgb(0x82AAFF), on_accent: rgb(0x171512), rest: rgb(0xC3E88D), on_rest: rgb(0x171512), danger: rgb(0xFF757F),
        },
    },
    ThemeMeta {
        label: "Poimandres",
        light: false,
        palette: Palette {
            bg: rgb(0x171922), surface: rgb(0x1B1E28), ink: rgb(0xE4F0FB), ink_muted: rgb(0xA6ACCD), line: rgb(0x252B37),
            accent: rgb(0x5DE4C7), on_accent: rgb(0x171512), rest: rgb(0x5FE4C8), on_rest: rgb(0x171512), danger: rgb(0xD0679D),
        },
    },
    ThemeMeta {
        label: "Oxocarbon",
        light: false,
        palette: Palette {
            bg: rgb(0x0F0F0F), surface: rgb(0x161616), ink: rgb(0xF2F4F8), ink_muted: rgb(0x8D8D8D), line: rgb(0x262626),
            accent: rgb(0x33B1FF), on_accent: rgb(0x171512), rest: rgb(0x35B2FF), on_rest: rgb(0x171512), danger: rgb(0xEE5396),
        },
    },
    ThemeMeta {
        label: "Modus Vivendi",
        light: false,
        palette: Palette {
            bg: rgb(0x1E1E1E), surface: rgb(0x000000), ink: rgb(0xFFFFFF), ink_muted: rgb(0x989898), line: rgb(0x4B4B4B),
            accent: rgb(0x2FAFFF), on_accent: rgb(0x171512), rest: rgb(0x79A8FF), on_rest: rgb(0x171512), danger: rgb(0xFF5F59),
        },
    },
    ThemeMeta {
        label: "Iceberg",
        light: false,
        palette: Palette {
            bg: rgb(0x0F1117), surface: rgb(0x161821), ink: rgb(0xC6C8D1), ink_muted: rgb(0x7B8096), line: rgb(0x1E2132),
            accent: rgb(0x84A0C6), on_accent: rgb(0x171512), rest: rgb(0x89B8C2), on_rest: rgb(0x171512), danger: rgb(0xE27878),
        },
    },
    ThemeMeta {
        label: "Dark Modern",
        light: false,
        palette: Palette {
            bg: rgb(0x181818), surface: rgb(0x1F1F1F), ink: rgb(0xCCCCCC), ink_muted: rgb(0x9D9D9D), line: rgb(0x2B2B2B),
            accent: rgb(0x1A83D3), on_accent: rgb(0x171512), rest: rgb(0xCE9178), on_rest: rgb(0x171512), danger: rgb(0xF85149),
        },
    },
    ThemeMeta {
        label: "Darcula",
        light: false,
        palette: Palette {
            bg: rgb(0x3C3F41), surface: rgb(0x2B2B2B), ink: rgb(0xEBEAE6), ink_muted: rgb(0xA9A9A7), line: rgb(0x323232),
            accent: rgb(0x75ACF3), on_accent: rgb(0x171512), rest: rgb(0x9EAF91), on_rest: rgb(0x171512), danger: rgb(0xFA8885),
        },
    },
    ThemeMeta {
        label: "Xcode Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x2A2C2F), surface: rgb(0x1F1F24), ink: rgb(0xDFDFE0), ink_muted: rgb(0x929297), line: rgb(0x38383D),
            accent: rgb(0x57A5F4), on_accent: rgb(0x171512), rest: rgb(0xFC6A5D), on_rest: rgb(0x171512), danger: rgb(0xFA5D53),
        },
    },
    ThemeMeta {
        label: "Material Darker",
        light: false,
        palette: Palette {
            bg: rgb(0x1A1A1A), surface: rgb(0x212121), ink: rgb(0xC2CDD1), ink_muted: rgb(0x858889), line: rgb(0x292929),
            accent: rgb(0xFF9800), on_accent: rgb(0x171512), rest: rgb(0xC3E88D), on_rest: rgb(0x171512), danger: rgb(0xF07178),
        },
    },
    ThemeMeta {
        label: "Doom One",
        light: false,
        palette: Palette {
            bg: rgb(0x21242B), surface: rgb(0x282C34), ink: rgb(0xD3D7DD), ink_muted: rgb(0x9CA0A4), line: rgb(0x3F444A),
            accent: rgb(0x51AFEF), on_accent: rgb(0x171512), rest: rgb(0x98BE65), on_rest: rgb(0x171512), danger: rgb(0xFF6C6B),
        },
    },
    ThemeMeta {
        label: "Sonokai",
        light: false,
        palette: Palette {
            bg: rgb(0x222327), surface: rgb(0x2C2E34), ink: rgb(0xE2E2E3), ink_muted: rgb(0x90959F), line: rgb(0x414550),
            accent: rgb(0x76CCE0), on_accent: rgb(0x171512), rest: rgb(0xE7C664), on_rest: rgb(0x171512), danger: rgb(0xFC5D7C),
        },
    },
    ThemeMeta {
        label: "Gruvbox Material",
        light: false,
        palette: Palette {
            bg: rgb(0x1B1B1B), surface: rgb(0x282828), ink: rgb(0xE3D3B8), ink_muted: rgb(0xA89984), line: rgb(0x45403D),
            accent: rgb(0xA9B665), on_accent: rgb(0x171512), rest: rgb(0x89B482), on_rest: rgb(0x171512), danger: rgb(0xEA6962),
        },
    },
    ThemeMeta {
        label: "Vesper",
        light: false,
        palette: Palette {
            bg: rgb(0x101010), surface: rgb(0x101010), ink: rgb(0xFFFFFF), ink_muted: rgb(0xA0A0A0), line: rgb(0x282828),
            accent: rgb(0xFFC799), on_accent: rgb(0x171512), rest: rgb(0x99FFE4), on_rest: rgb(0x171512), danger: rgb(0xFF8080),
        },
    },
    ThemeMeta {
        label: "Andromeda",
        light: false,
        palette: Palette {
            bg: rgb(0x20232A), surface: rgb(0x23262E), ink: rgb(0xD5CED9), ink_muted: rgb(0xA0A1A7), line: rgb(0x1B1D23),
            accent: rgb(0x00E8C6), on_accent: rgb(0x171512), rest: rgb(0x96E072), on_rest: rgb(0x171512), danger: rgb(0xFC644D),
        },
    },
    ThemeMeta {
        label: "Shades of Purple",
        light: false,
        palette: Palette {
            bg: rgb(0x1E1E3F), surface: rgb(0x2D2B55), ink: rgb(0xFFFFFF), ink_muted: rgb(0xA599E9), line: rgb(0x25254B),
            accent: rgb(0xFAD000), on_accent: rgb(0x171512), rest: rgb(0xA5FF90), on_rest: rgb(0x171512), danger: rgb(0xF16E6C),
        },
    },
    ThemeMeta {
        label: "Carbonfox",
        light: false,
        palette: Palette {
            bg: rgb(0x0C0C0C), surface: rgb(0x161616), ink: rgb(0xF2F4F8), ink_muted: rgb(0x7E7F81), line: rgb(0x353535),
            accent: rgb(0x78A9FF), on_accent: rgb(0x171512), rest: rgb(0x25BE6A), on_rest: rgb(0x171512), danger: rgb(0xEE5396),
        },
    },
    ThemeMeta {
        label: "Duskfox",
        light: false,
        palette: Palette {
            bg: rgb(0x191726), surface: rgb(0x232136), ink: rgb(0xE0DEF4), ink_muted: rgb(0x8B86A5), line: rgb(0x373354),
            accent: rgb(0x569FBA), on_accent: rgb(0x171512), rest: rgb(0xA3BE8C), on_rest: rgb(0x171512), danger: rgb(0xEB6F92),
        },
    },
    ThemeMeta {
        label: "Vitesse Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x121212), surface: rgb(0x121212), ink: rgb(0xCECABE), ink_muted: rgb(0x858480), line: rgb(0x191919),
            accent: rgb(0x4D9375), on_accent: rgb(0x171512), rest: rgb(0xC98A7D), on_rest: rgb(0x171512), danger: rgb(0xCB7676),
        },
    },
    ThemeMeta {
        label: "Paper",
        light: true,
        palette: Palette {
            bg: rgb(0xF7F8FA), surface: rgb(0xFFFFFF), ink: rgb(0x1C1F24), ink_muted: rgb(0x6A727F), line: rgb(0xDCE0E6),
            accent: rgb(0x1F6EE8), on_accent: rgb(0xFFF9F0), rest: rgb(0x2F7D32), on_rest: rgb(0xFFF9F0), danger: rgb(0xD63333),
        },
    },
    ThemeMeta {
        label: "Linen",
        light: true,
        palette: Palette {
            bg: rgb(0xF6F1E7), surface: rgb(0xFBF7EF), ink: rgb(0x211D19), ink_muted: rgb(0x766C5F), line: rgb(0xDDD3C1),
            accent: rgb(0x1B79B2), on_accent: rgb(0xFFF9F0), rest: rgb(0x4F7A12), on_rest: rgb(0xFFF9F0), danger: rgb(0xC83232),
        },
    },
    ThemeMeta {
        label: "Catppuccin Latte",
        light: true,
        palette: Palette {
            bg: rgb(0xE6E9EF), surface: rgb(0xEFF1F5), ink: rgb(0x1B1B1F), ink_muted: rgb(0x65687D), line: rgb(0xCCD0DA),
            accent: rgb(0x8839EF), on_accent: rgb(0xFFF9F0), rest: rgb(0x347726), on_rest: rgb(0xFFF9F0), danger: rgb(0xD00F39),
        },
    },
    ThemeMeta {
        label: "Solarized Light",
        light: true,
        palette: Palette {
            bg: rgb(0xEEE8D5), surface: rgb(0xFDF6E3), ink: rgb(0x0A1F24), ink_muted: rgb(0x566C74), line: rgb(0xDDD6C1),
            accent: rgb(0x1F6EA4), on_accent: rgb(0xFFF9F0), rest: rgb(0x1E746F), on_rest: rgb(0xFFF9F0), danger: rgb(0xC3302E),
        },
    },
    ThemeMeta {
        label: "Rosé Pine Dawn",
        light: true,
        palette: Palette {
            bg: rgb(0xF2E9E1), surface: rgb(0xFAF4ED), ink: rgb(0x1D1A21), ink_muted: rgb(0x6B6782), line: rgb(0xDFDAD9),
            accent: rgb(0x286983), on_accent: rgb(0xFFF9F0), rest: rgb(0x8E6126), on_rest: rgb(0xFFF9F0), danger: rgb(0x98566A),
        },
    },
    ThemeMeta {
        label: "Gruvbox Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF2E5BC), surface: rgb(0xFBF1C7), ink: rgb(0x1B1816), ink_muted: rgb(0x70645B), line: rgb(0xE0D0A8),
            accent: rgb(0x076678), on_accent: rgb(0xFFF9F0), rest: rgb(0x6E690F), on_rest: rgb(0xFFF9F0), danger: rgb(0x9D0006),
        },
    },
    ThemeMeta {
        label: "Ayu Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF0F1F2), surface: rgb(0xFCFCFC), ink: rgb(0x1E1E1E), ink_muted: rgb(0x696E74), line: rgb(0xE1E3E6),
            accent: rgb(0x9F6431), on_accent: rgb(0xFFF9F0), rest: rgb(0x5B7708), on_rest: rgb(0xFFF9F0), danger: rgb(0xBC4646),
        },
    },
    ThemeMeta {
        label: "Everforest Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF4F0D9), surface: rgb(0xFDF6E3), ink: rgb(0x1C1D1E), ink_muted: rgb(0x676F66), line: rgb(0xE6E2CC),
            accent: rgb(0x2D7C5F), on_accent: rgb(0xFFF9F0), rest: rgb(0x667407), on_rest: rgb(0xFFF9F0), danger: rgb(0xBC4443),
        },
    },
    ThemeMeta {
        label: "Tokyo Night Day",
        light: true,
        palette: Palette {
            bg: rgb(0xD5D6DB), surface: rgb(0xE1E2E7), ink: rgb(0x10131D), ink_muted: rgb(0x4E5B8D), line: rgb(0xC8C9D0),
            accent: rgb(0x2662B6), on_accent: rgb(0xFFF9F0), rest: rgb(0x4C6434), on_rest: rgb(0xFFF9F0), danger: rgb(0xA23A3C),
        },
    },
    ThemeMeta {
        label: "Kanagawa Lotus",
        light: true,
        palette: Palette {
            bg: rgb(0xE5DDB0), surface: rgb(0xF2ECBC), ink: rgb(0x171516), ink_muted: rgb(0x63615B), line: rgb(0xDCD5AC),
            accent: rgb(0x496392), on_accent: rgb(0xFFF9F0), rest: rgb(0x55673D), on_rest: rgb(0xFFF9F0), danger: rgb(0xAA3949),
        },
    },
    ThemeMeta {
        label: "One Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF0F0F0), surface: rgb(0xFAFAFA), ink: rgb(0x1E1D1F), ink_muted: rgb(0x696C77), line: rgb(0xE5E5E6),
            accent: rgb(0x3C6EDC), on_accent: rgb(0xFFF9F0), rest: rgb(0x407A40), on_rest: rgb(0xFFF9F0), danger: rgb(0xB94940),
        },
    },
    ThemeMeta {
        label: "Light Owl",
        light: true,
        palette: Palette {
            bg: rgb(0xF0F0F0), surface: rgb(0xFBFBFB), ink: rgb(0x1F1D23), ink_muted: rgb(0x6D6B7F), line: rgb(0xE0E0E0),
            accent: rgb(0x27807A), on_accent: rgb(0xFFF9F0), rest: rgb(0xA45757), on_rest: rgb(0xFFF9F0), danger: rgb(0xC73938),
        },
    },
    ThemeMeta {
        label: "Dayfox",
        light: true,
        palette: Palette {
            bg: rgb(0xE4DCD4), surface: rgb(0xF6F2EE), ink: rgb(0x1B1421), ink_muted: rgb(0x69605E), line: rgb(0xD3C7BB),
            accent: rgb(0x2848A9), on_accent: rgb(0xFFF9F0), rest: rgb(0x396847), on_rest: rgb(0xFFF9F0), danger: rgb(0xA5222F),
        },
    },
    ThemeMeta {
        label: "Flexoki Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF2F0E5), surface: rgb(0xFFFCF0), ink: rgb(0x100F0F), ink_muted: rgb(0x6E6D68), line: rgb(0xE6E4D9),
            accent: rgb(0x205EA6), on_accent: rgb(0xFFF9F0), rest: rgb(0x227972), on_rest: rgb(0xFFF9F0), danger: rgb(0xAF3029),
        },
    },
    ThemeMeta {
        label: "GitHub Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF6F8FA), surface: rgb(0xFFFFFF), ink: rgb(0x1D2025), ink_muted: rgb(0x656D76), line: rgb(0xD0D7DE),
            accent: rgb(0x0969DA), on_accent: rgb(0xFFF9F0), rest: rgb(0x0A3069), on_rest: rgb(0xFFF9F0), danger: rgb(0xCF222E),
        },
    },
    ThemeMeta {
        label: "Tomorrow",
        light: true,
        palette: Palette {
            bg: rgb(0xF2F2F2), surface: rgb(0xFFFFFF), ink: rgb(0x1F1D1C), ink_muted: rgb(0x6E6F6C), line: rgb(0xE0E0E0),
            accent: rgb(0x4271AE), on_accent: rgb(0xFFF9F0), rest: rgb(0x627705), on_rest: rgb(0xFFF9F0), danger: rgb(0xC82829),
        },
    },
    ThemeMeta {
        label: "Iceberg Light",
        light: true,
        palette: Palette {
            bg: rgb(0xDCDFE7), surface: rgb(0xE8E9EC), ink: rgb(0x17161B), ink_muted: rgb(0x5D6279), line: rgb(0xCAD0DE),
            accent: rgb(0x2D539E), on_accent: rgb(0xFFF9F0), rest: rgb(0x356884), on_rest: rgb(0xFFF9F0), danger: rgb(0xA14363),
        },
    },
    ThemeMeta {
        label: "Modus Operandi",
        light: true,
        palette: Palette {
            bg: rgb(0xF2F2F2), surface: rgb(0xFFFFFF), ink: rgb(0x000000), ink_muted: rgb(0x595959), line: rgb(0xAAAAAA),
            accent: rgb(0x0031A9), on_accent: rgb(0xFFF9F0), rest: rgb(0x2544BB), on_rest: rgb(0xFFF9F0), danger: rgb(0xA60000),
        },
    },
    ThemeMeta {
        label: "Selenized Light",
        light: true,
        palette: Palette {
            bg: rgb(0xECE3CC), surface: rgb(0xFBF3DB), ink: rgb(0x171A19), ink_muted: rgb(0x53676D), line: rgb(0xD5CDB6),
            accent: rgb(0x0368BF), on_accent: rgb(0xFFF9F0), rest: rgb(0x047269), on_rest: rgb(0xFFF9F0), danger: rgb(0xC5212C),
        },
    },
    ThemeMeta {
        label: "Quiet Light",
        light: true,
        palette: Palette {
            bg: rgb(0xECECEC), surface: rgb(0xF5F5F5), ink: rgb(0x1E1C1B), ink_muted: rgb(0x6B6B6B), line: rgb(0xDCDCDC),
            accent: rgb(0x705697), on_accent: rgb(0xFFF9F0), rest: rgb(0x3D7825), on_rest: rgb(0xFFF9F0), danger: rgb(0xAA3731),
        },
    },
    ThemeMeta {
        label: "PaperColor",
        light: true,
        palette: Palette {
            bg: rgb(0xE4E4E4), surface: rgb(0xEEEEEE), ink: rgb(0x1B1918), ink_muted: rgb(0x676666), line: rgb(0xD0D0D0),
            accent: rgb(0x005FAF), on_accent: rgb(0xFFF9F0), rest: rgb(0x517005), on_rest: rgb(0xFFF9F0), danger: rgb(0xAF0000),
        },
    },
    ThemeMeta {
        label: "Light Modern",
        light: true,
        palette: Palette {
            bg: rgb(0xF8F8F8), surface: rgb(0xFFFFFF), ink: rgb(0x22201F), ink_muted: rgb(0x727272), line: rgb(0xE5E5E5),
            accent: rgb(0x005FB8), on_accent: rgb(0xFFF9F0), rest: rgb(0xA31515), on_rest: rgb(0xFFF9F0), danger: rgb(0xC7463F),
        },
    },
    ThemeMeta {
        label: "IntelliJ Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF7F8FA), surface: rgb(0xFFFFFF), ink: rgb(0x080808), ink_muted: rgb(0x6C707E), line: rgb(0xEBECF0),
            accent: rgb(0x326DE1), on_accent: rgb(0xFFF9F0), rest: rgb(0x067D17), on_rest: rgb(0xFFF9F0), danger: rgb(0xD13948),
        },
    },
    ThemeMeta {
        label: "Xcode Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF2F2F7), surface: rgb(0xFFFFFF), ink: rgb(0x1E1D1D), ink_muted: rgb(0x6E6E72), line: rgb(0xDCDCE0),
            accent: rgb(0x036FE5), on_accent: rgb(0xFFF9F0), rest: rgb(0xC41A16), on_rest: rgb(0xFFF9F0), danger: rgb(0xCE352C),
        },
    },
    ThemeMeta {
        label: "Dawnfox",
        light: true,
        palette: Palette {
            bg: rgb(0xEBE5DF), surface: rgb(0xFAF4ED), ink: rgb(0x1B181F), ink_muted: rgb(0x686479), line: rgb(0xBDBFC9),
            accent: rgb(0x286983), on_accent: rgb(0xFFF9F0), rest: rgb(0x516D60), on_rest: rgb(0xFFF9F0), danger: rgb(0x945367),
        },
    },
    ThemeMeta {
        label: "Vitesse Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF7F7F7), surface: rgb(0xFFFFFF), ink: rgb(0x21201C), ink_muted: rgb(0x72726F), line: rgb(0xF0F0F0),
            accent: rgb(0x1C6B48), on_accent: rgb(0xFFF9F0), rest: rgb(0xA36052), on_rest: rgb(0xFFF9F0), danger: rgb(0xAB5959),
        },
    },
    ThemeMeta {
        label: "Gruvbox Material Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF2E5BC), surface: rgb(0xFBF1C7), ink: rgb(0x201712), ink_muted: rgb(0x71655A), line: rgb(0xE5D5AD),
            accent: rgb(0x646D2B), on_accent: rgb(0xFFF9F0), rest: rgb(0x476F55), on_rest: rgb(0xFFF9F0), danger: rgb(0xAE4443),
        },
    },
    ThemeMeta {
        label: "Alabaster",
        light: true,
        palette: Palette {
            bg: rgb(0xEEEEEE), surface: rgb(0xF7F7F7), ink: rgb(0x000000), ink_muted: rgb(0x6C6C6C), line: rgb(0xDDDDDD),
            accent: rgb(0x325CC0), on_accent: rgb(0xFFF9F0), rest: rgb(0x3B7A22), on_rest: rgb(0xFFF9F0), danger: rgb(0xAA3731),
        },
    },
    ThemeMeta {
        label: "Monokai Pro",
        light: false,
        palette: Palette {
            bg: rgb(0x221F22), surface: rgb(0x2D2A2E), ink: rgb(0xFCFCFA), ink_muted: rgb(0x939293), line: rgb(0x403E41),
            accent: rgb(0xFFD866), on_accent: rgb(0x171512), rest: rgb(0xFFD868), on_rest: rgb(0x171512), danger: rgb(0xFF6188),
        },
    },
    ThemeMeta {
        label: "Everblush",
        light: false,
        palette: Palette {
            bg: rgb(0x101619), surface: rgb(0x141B1E), ink: rgb(0xDADADA), ink_muted: rgb(0x899396), line: rgb(0x232A2D),
            accent: rgb(0x67B0E8), on_accent: rgb(0x171512), rest: rgb(0x8CCF7E), on_rest: rgb(0x171512), danger: rgb(0xE57474),
        },
    },
    ThemeMeta {
        label: "Jellybeans",
        light: false,
        palette: Palette {
            bg: rgb(0x0E0E0E), surface: rgb(0x151515), ink: rgb(0xE8E8D3), ink_muted: rgb(0x888888), line: rgb(0x262626),
            accent: rgb(0x8197BF), on_accent: rgb(0x171512), rest: rgb(0x99AD6A), on_rest: rgb(0x171512), danger: rgb(0xCF6A4C),
        },
    },
    ThemeMeta {
        label: "Srcery",
        light: false,
        palette: Palette {
            bg: rgb(0x141312), surface: rgb(0x1C1B19), ink: rgb(0xFCE8C3), ink_muted: rgb(0x918175), line: rgb(0x303030),
            accent: rgb(0xFBB829), on_accent: rgb(0x171512), rest: rgb(0x519F50), on_rest: rgb(0x171512), danger: rgb(0xF04036),
        },
    },
    ThemeMeta {
        label: "Terafox",
        light: false,
        palette: Palette {
            bg: rgb(0x0F1C1E), surface: rgb(0x152528), ink: rgb(0xE6EAEA), ink_muted: rgb(0x7F9195), line: rgb(0x1D3337),
            accent: rgb(0x5A93AA), on_accent: rgb(0x171512), rest: rgb(0x7AA4A1), on_rest: rgb(0x171512), danger: rgb(0xE85C51),
        },
    },
    ThemeMeta {
        label: "Edge Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x222327), surface: rgb(0x2C2E34), ink: rgb(0xD5DBE2), ink_muted: rgb(0x9095A0), line: rgb(0x363944),
            accent: rgb(0x6CB6EB), on_accent: rgb(0x171512), rest: rgb(0xA0C980), on_rest: rgb(0x171512), danger: rgb(0xEC7279),
        },
    },
    ThemeMeta {
        label: "Eighties",
        light: false,
        palette: Palette {
            bg: rgb(0x252525), surface: rgb(0x2D2D2D), ink: rgb(0xD8D8D6), ink_muted: rgb(0x999999), line: rgb(0x393939),
            accent: rgb(0x6699CC), on_accent: rgb(0x171512), rest: rgb(0x99CC99), on_rest: rgb(0x171512), danger: rgb(0xF2777A),
        },
    },
    ThemeMeta {
        label: "Panda",
        light: false,
        palette: Palette {
            bg: rgb(0x1F2021), surface: rgb(0x292A2B), ink: rgb(0xE6E6E6), ink_muted: rgb(0x8C919C), line: rgb(0x31353A),
            accent: rgb(0xFF75B5), on_accent: rgb(0x171512), rest: rgb(0x19F9D8), on_rest: rgb(0x171512), danger: rgb(0xFA5185),
        },
    },
    ThemeMeta {
        label: "Cyberdream",
        light: false,
        palette: Palette {
            bg: rgb(0x101214), surface: rgb(0x16181A), ink: rgb(0xFFFFFF), ink_muted: rgb(0x7B8496), line: rgb(0x1E2124),
            accent: rgb(0x5EA1FF), on_accent: rgb(0x171512), rest: rgb(0x5EFF6C), on_rest: rgb(0x171512), danger: rgb(0xFF6E5E),
        },
    },
    ThemeMeta {
        label: "Mariana",
        light: false,
        palette: Palette {
            bg: rgb(0x272E36), surface: rgb(0x303841), ink: rgb(0xE1E6ED), ink_muted: rgb(0xA6ACB9), line: rgb(0x3B4550),
            accent: rgb(0x6699CC), on_accent: rgb(0x171512), rest: rgb(0x99C794), on_rest: rgb(0x171512), danger: rgb(0xE98188),
        },
    },
    ThemeMeta {
        label: "Embark",
        light: false,
        palette: Palette {
            bg: rgb(0x17152A), surface: rgb(0x1E1C31), ink: rgb(0xCBE3E7), ink_muted: rgb(0x8A889D), line: rgb(0x2D2B40),
            accent: rgb(0xA37ACC), on_accent: rgb(0x171512), rest: rgb(0xA1EFD3), on_rest: rgb(0x171512), danger: rgb(0xF48FB1),
        },
    },
    ThemeMeta {
        label: "Spacemacs Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x212026), surface: rgb(0x292B2E), ink: rgb(0xD7D6D4), ink_muted: rgb(0x919190), line: rgb(0x34323E),
            accent: rgb(0xBC6EC5), on_accent: rgb(0x171512), rest: rgb(0x4AA085), on_rest: rgb(0x171512), danger: rgb(0xE76B67),
        },
    },
    ThemeMeta {
        label: "Melange Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x221F1D), surface: rgb(0x292522), ink: rgb(0xECE1D7), ink_muted: rgb(0xA38D78), line: rgb(0x34302C),
            accent: rgb(0xE49B5D), on_accent: rgb(0x171512), rest: rgb(0xA3A9CE), on_rest: rgb(0x171512), danger: rgb(0xD47766),
        },
    },
    ThemeMeta {
        label: "Edge Light",
        light: true,
        palette: Palette {
            bg: rgb(0xEEF1F4), surface: rgb(0xFAFAFA), ink: rgb(0x1E1E1F), ink_muted: rgb(0x676E7B), line: rgb(0xDDE2E7),
            accent: rgb(0x4C71B0), on_accent: rgb(0xFFF9F0), rest: rgb(0x53782E), on_rest: rgb(0xFFF9F0), danger: rgb(0xB24E4E),
        },
    },
    ThemeMeta {
        label: "Monokai Pro Light",
        light: true,
        palette: Palette {
            bg: rgb(0xEDE7E5), surface: rgb(0xFAF4F2), ink: rgb(0x1D191C), ink_muted: rgb(0x6C676A), line: rgb(0xE0D9D7),
            accent: rgb(0xBE3F65), on_accent: rgb(0xFFF9F0), rest: rgb(0x945B10), on_rest: rgb(0xFFF9F0), danger: rgb(0xB53D61),
        },
    },
    ThemeMeta {
        label: "Alucard",
        light: true,
        palette: Palette {
            bg: rgb(0xF3EEDA), surface: rgb(0xFFFBEB), ink: rgb(0x1E1D1D), ink_muted: rgb(0x635D97), line: rgb(0xE6E0CB),
            accent: rgb(0x644AC9), on_accent: rgb(0xFFF9F0), rest: rgb(0x7F6A15), on_rest: rgb(0xFFF9F0), danger: rgb(0xC5392A),
        },
    },
    ThemeMeta {
        label: "Zenbones",
        light: true,
        palette: Palette {
            bg: rgb(0xE6E2E0), surface: rgb(0xF0EDEC), ink: rgb(0x17191A), ink_muted: rgb(0x6E635E), line: rgb(0xD9D3CF),
            accent: rgb(0x286486), on_accent: rgb(0xFFF9F0), rest: rgb(0x4F6C31), on_rest: rgb(0xFFF9F0), danger: rgb(0xA8334C),
        },
    },
    ThemeMeta {
        label: "Spacemacs Light",
        light: true,
        palette: Palette {
            bg: rgb(0xEFEAE9), surface: rgb(0xFBF8EF), ink: rgb(0x201A20), ink_muted: rgb(0x726775), line: rgb(0xE3DEDD),
            accent: rgb(0x6C3163), on_accent: rgb(0xFFF9F0), rest: rgb(0x2A7760), on_rest: rgb(0xFFF9F0), danger: rgb(0xCF221F),
        },
    },
    ThemeMeta {
        label: "Leuven",
        light: true,
        palette: Palette {
            bg: rgb(0xF3F3F3), surface: rgb(0xFFFFFF), ink: rgb(0x1F1E1D), ink_muted: rgb(0x706F69), line: rgb(0xE1E1E1),
            accent: rgb(0x335EA8), on_accent: rgb(0xFFF9F0), rest: rgb(0x008000), on_rest: rgb(0xFFF9F0), danger: rgb(0xC3080D),
        },
    },
    ThemeMeta {
        label: "Doom One Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF0F0F0), surface: rgb(0xFAFAFA), ink: rgb(0x1E1D1F), ink_muted: rgb(0x6A6D72), line: rgb(0xDFDFDF),
            accent: rgb(0x3C6DD9), on_accent: rgb(0xFFF9F0), rest: rgb(0x417A41), on_rest: rgb(0xFFF9F0), danger: rgb(0xB94940),
        },
    },
    ThemeMeta {
        label: "Tokyo Night Moon",
        light: false,
        palette: Palette {
            bg: rgb(0x1E2030), surface: rgb(0x222436), ink: rgb(0xC8D3F5), ink_muted: rgb(0x828BB8), line: rgb(0x363A58),
            accent: rgb(0x82AAFF), on_accent: rgb(0x171512), rest: rgb(0xC3E88D), on_rest: rgb(0x171512), danger: rgb(0xFF757F),
        },
    },
    ThemeMeta {
        label: "Nordfox",
        light: false,
        palette: Palette {
            bg: rgb(0x232831), surface: rgb(0x2E3440), ink: rgb(0xE3E3E1), ink_muted: rgb(0x989CA2), line: rgb(0x3B4252),
            accent: rgb(0x81A1C1), on_accent: rgb(0x171512), rest: rgb(0xA3BE8C), on_rest: rgb(0x171512), danger: rgb(0xD3878E),
        },
    },
    ThemeMeta {
        label: "Selenized Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x0D3540), surface: rgb(0x103C48), ink: rgb(0xDEE6E4), ink_muted: rgb(0x8FA3A7), line: rgb(0x1D4F5C),
            accent: rgb(0x58A6FF), on_accent: rgb(0x171512), rest: rgb(0x41C7B9), on_rest: rgb(0x171512), danger: rgb(0xF37C76),
        },
    },
    ThemeMeta {
        label: "Vague",
        light: false,
        palette: Palette {
            bg: rgb(0x101011), surface: rgb(0x141415), ink: rgb(0xCDCDCD), ink_muted: rgb(0x878787), line: rgb(0x252530),
            accent: rgb(0x6E94B2), on_accent: rgb(0x171512), rest: rgb(0xE8B589), on_rest: rgb(0x171512), danger: rgb(0xD8647E),
        },
    },
    ThemeMeta {
        label: "Moonfly",
        light: false,
        palette: Palette {
            bg: rgb(0x121212), surface: rgb(0x080808), ink: rgb(0xBEBEBD), ink_muted: rgb(0x808080), line: rgb(0x262626),
            accent: rgb(0x80A0FF), on_accent: rgb(0x171512), rest: rgb(0xC6C684), on_rest: rgb(0x171512), danger: rgb(0xFF5454),
        },
    },
    ThemeMeta {
        label: "Material Ocean",
        light: false,
        palette: Palette {
            bg: rgb(0x090B10), surface: rgb(0x0F111A), ink: rgb(0xBDC1D8), ink_muted: rgb(0x717CB4), line: rgb(0x1F2233),
            accent: rgb(0x80CBC4), on_accent: rgb(0x171512), rest: rgb(0xC3E88D), on_rest: rgb(0x171512), danger: rgb(0xF07178),
        },
    },
    ThemeMeta {
        label: "Oldworld",
        light: false,
        palette: Palette {
            bg: rgb(0x121213), surface: rgb(0x161617), ink: rgb(0xC9C7CD), ink_muted: rgb(0x8B8693), line: rgb(0x2A2A2D),
            accent: rgb(0x92A2D5), on_accent: rgb(0x171512), rest: rgb(0x90B99F), on_rest: rgb(0x171512), danger: rgb(0xEA83A5),
        },
    },
    ThemeMeta {
        label: "Challenger Deep",
        light: false,
        palette: Palette {
            bg: rgb(0x100E23), surface: rgb(0x1E1C31), ink: rgb(0xCBE3E7), ink_muted: rgb(0x8A889D), line: rgb(0x2B2943),
            accent: rgb(0x906CFF), on_accent: rgb(0x171512), rest: rgb(0xFFE9AA), on_rest: rgb(0x171512), danger: rgb(0xFF8080),
        },
    },
    ThemeMeta {
        label: "Noctis",
        light: false,
        palette: Palette {
            bg: rgb(0x03191B), surface: rgb(0x052529), ink: rgb(0xBDD2D3), ink_muted: rgb(0x678E93), line: rgb(0x0D3A3F),
            accent: rgb(0x40D4E7), on_accent: rgb(0x171512), rest: rgb(0x49E9A6), on_rest: rgb(0x171512), danger: rgb(0xDE6136),
        },
    },
    ThemeMeta {
        label: "Aura Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x110F18), surface: rgb(0x15141B), ink: rgb(0xEDECEE), ink_muted: rgb(0x8A8A8E), line: rgb(0x2B2838),
            accent: rgb(0xA277FF), on_accent: rgb(0x171512), rest: rgb(0x61FFCA), on_rest: rgb(0x171512), danger: rgb(0xFF6767),
        },
    },
    ThemeMeta {
        label: "Houston",
        light: false,
        palette: Palette {
            bg: rgb(0x13151A), surface: rgb(0x17191E), ink: rgb(0xEEF0F9), ink_muted: rgb(0x858B98), line: rgb(0x2A2D34),
            accent: rgb(0x00DAEF), on_accent: rgb(0x171512), rest: rgb(0xFFD493), on_rest: rgb(0x171512), danger: rgb(0xF4587E),
        },
    },
    ThemeMeta {
        label: "Lackluster",
        light: false,
        palette: Palette {
            bg: rgb(0x080808), surface: rgb(0x101010), ink: rgb(0xCCCCCC), ink_muted: rgb(0x7F7F7F), line: rgb(0x222222),
            accent: rgb(0x7788AA), on_accent: rgb(0x171512), rest: rgb(0x789978), on_rest: rgb(0x171512), danger: rgb(0xE74040),
        },
    },
    ThemeMeta {
        label: "Fleet Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x121212), surface: rgb(0x181818), ink: rgb(0xD6D6DD), ink_muted: rgb(0x898989), line: rgb(0x2A2A2A),
            accent: rgb(0x87C3FF), on_accent: rgb(0x171512), rest: rgb(0xE394DC), on_rest: rgb(0x171512), danger: rgb(0xFF6A6A),
        },
    },
    ThemeMeta {
        label: "Melange Light",
        light: true,
        palette: Palette {
            bg: rgb(0xE9E5E1), surface: rgb(0xF1F1F1), ink: rgb(0x1E1815), ink_muted: rgb(0x796255), line: rgb(0xDDD6D0),
            accent: rgb(0xB65A01), on_accent: rgb(0xFFF9F0), rest: rgb(0x3A684A), on_rest: rgb(0xFFF9F0), danger: rgb(0xBF0021),
        },
    },
    ThemeMeta {
        label: "Bluloco Light",
        light: true,
        palette: Palette {
            bg: rgb(0xEFEFEF), surface: rgb(0xF9F9F9), ink: rgb(0x1D1C1E), ink_muted: rgb(0x6B6C73), line: rgb(0xE0E0E0),
            accent: rgb(0x275FE4), on_accent: rgb(0xFFF9F0), rest: rgb(0x227C41), on_rest: rgb(0xFFF9F0), danger: rgb(0xCE2751),
        },
    },
    ThemeMeta {
        label: "Noctis Lux",
        light: true,
        palette: Palette {
            bg: rgb(0xF6EDDA), surface: rgb(0xFEF8EC), ink: rgb(0x082225), ink_muted: rgb(0x4F7273), line: rgb(0xE8DCC4),
            accent: rgb(0x017888), on_accent: rgb(0xFFF9F0), rest: rgb(0x017C4C), on_rest: rgb(0xFFF9F0), danger: rgb(0xBB461E),
        },
    },
    ThemeMeta {
        label: "Min Light",
        light: true,
        palette: Palette {
            bg: rgb(0xF6F6F6), surface: rgb(0xFFFFFF), ink: rgb(0x212020), ink_muted: rgb(0x717171), line: rgb(0xE8E8E8),
            accent: rgb(0x1974CF), on_accent: rgb(0xFFF9F0), rest: rgb(0x2B5581), on_rest: rgb(0xFFF9F0), danger: rgb(0xD32F2F),
        },
    },
    ThemeMeta {
        label: "Material Lighter",
        light: true,
        palette: Palette {
            bg: rgb(0xEEEEEE), surface: rgb(0xFAFAFA), ink: rgb(0x191D1F), ink_muted: rgb(0x5E6E76), line: rgb(0xE0E0E0),
            accent: rgb(0x1E7980), on_accent: rgb(0xFFF9F0), rest: rgb(0x517724), on_rest: rgb(0xFFF9F0), danger: rgb(0xC83532),
        },
    },
    ThemeMeta {
        label: "Horizon Light",
        light: true,
        palette: Palette {
            bg: rgb(0xFADAD1), surface: rgb(0xFDF0ED), ink: rgb(0x17171C), ink_muted: rgb(0x6C6260), line: rgb(0xF2D8D1),
            accent: rgb(0xCF3B60), on_accent: rgb(0xFFF9F0), rest: rgb(0x1C6E75), on_rest: rgb(0xFFF9F0), danger: rgb(0xB4354C),
        },
    },
    ThemeMeta {
        label: "Pencil Light",
        light: true,
        palette: Palette {
            bg: rgb(0xE4E4E4), surface: rgb(0xF1F1F1), ink: rgb(0x1B1918), ink_muted: rgb(0x676666), line: rgb(0xDCDCDC),
            accent: rgb(0x036E98), on_accent: rgb(0xFFF9F0), rest: rgb(0x0A7452), on_rest: rgb(0xFFF9F0), danger: rgb(0xC30771),
        },
    },
    ThemeMeta {
        label: "High Contrast Dark",
        light: false,
        palette: Palette {
            bg: rgb(0x000000), surface: rgb(0x000000), ink: rgb(0xFFFFFF), ink_muted: rgb(0xC8C8C8), line: rgb(0x6F6F6F),
            accent: rgb(0x4CC9FF), on_accent: rgb(0x171512), rest: rgb(0xA6F28C), on_rest: rgb(0x171512), danger: rgb(0xFF7A7A),
        },
    },
    ThemeMeta {
        label: "High Contrast Light",
        light: true,
        palette: Palette {
            bg: rgb(0xFFFFFF), surface: rgb(0xFFFFFF), ink: rgb(0x000000), ink_muted: rgb(0x3D3D3D), line: rgb(0x878787),
            accent: rgb(0x0033CC), on_accent: rgb(0xFFF9F0), rest: rgb(0x1A5C00), on_rest: rgb(0xFFF9F0), danger: rgb(0xA00000),
        },
    },
];

pub(crate) fn meta(theme: Theme) -> &'static ThemeMeta {
    &THEMES[theme as usize]
}

pub(crate) fn palette(theme: Theme) -> Palette {
    meta(theme).palette
}

impl Theme {
    pub const ALL: [Theme; 124] = [
        Theme::Light,
        Theme::Dark,
        Theme::Midnight,
        Theme::Graphite,
        Theme::Lagoon,
        Theme::Navy,
        Theme::Mocha,
        Theme::TokyoNight,
        Theme::Gruvbox,
        Theme::Dracula,
        Theme::Nord,
        Theme::OneDark,
        Theme::Everforest,
        Theme::Kanagawa,
        Theme::RosePine,
        Theme::SolarizedDark,
        Theme::NightOwl,
        Theme::CatppuccinFrappe,
        Theme::CatppuccinMacchiato,
        Theme::Monokai,
        Theme::Palenight,
        Theme::AyuDark,
        Theme::AyuMirage,
        Theme::RosePineMoon,
        Theme::TokyoNightStorm,
        Theme::KanagawaDragon,
        Theme::Nightfox,
        Theme::FlexokiDark,
        Theme::GitHubDark,
        Theme::GitHubDimmed,
        Theme::Zenburn,
        Theme::TomorrowNight,
        Theme::OceanicNext,
        Theme::Horizon,
        Theme::Cobalt2,
        Theme::Synthwave,
        Theme::Moonlight,
        Theme::Poimandres,
        Theme::Oxocarbon,
        Theme::ModusVivendi,
        Theme::Iceberg,
        Theme::DarkModern,
        Theme::Darcula,
        Theme::XcodeDark,
        Theme::MaterialDarker,
        Theme::DoomOne,
        Theme::Sonokai,
        Theme::GruvboxMaterial,
        Theme::Vesper,
        Theme::Andromeda,
        Theme::ShadesOfPurple,
        Theme::Carbonfox,
        Theme::Duskfox,
        Theme::VitesseDark,
        Theme::Paper,
        Theme::Linen,
        Theme::Latte,
        Theme::SolarizedLight,
        Theme::RosePineDawn,
        Theme::GruvboxLight,
        Theme::AyuLight,
        Theme::EverforestLight,
        Theme::TokyoNightDay,
        Theme::KanagawaLotus,
        Theme::OneLight,
        Theme::LightOwl,
        Theme::Dayfox,
        Theme::FlexokiLight,
        Theme::GitHubLight,
        Theme::Tomorrow,
        Theme::IcebergLight,
        Theme::ModusOperandi,
        Theme::SelenizedLight,
        Theme::QuietLight,
        Theme::PaperColor,
        Theme::LightModern,
        Theme::IntelliJLight,
        Theme::XcodeLight,
        Theme::Dawnfox,
        Theme::VitesseLight,
        Theme::GruvboxMaterialLight,
        Theme::Alabaster,
        Theme::MonokaiPro,
        Theme::Everblush,
        Theme::Jellybeans,
        Theme::Srcery,
        Theme::Terafox,
        Theme::EdgeDark,
        Theme::Eighties,
        Theme::Panda,
        Theme::Cyberdream,
        Theme::Mariana,
        Theme::Embark,
        Theme::SpacemacsDark,
        Theme::MelangeDark,
        Theme::EdgeLight,
        Theme::MonokaiProLight,
        Theme::Alucard,
        Theme::Zenbones,
        Theme::SpacemacsLight,
        Theme::Leuven,
        Theme::DoomOneLight,
        Theme::TokyoNightMoon,
        Theme::Nordfox,
        Theme::SelenizedDark,
        Theme::Vague,
        Theme::Moonfly,
        Theme::MaterialOcean,
        Theme::Oldworld,
        Theme::ChallengerDeep,
        Theme::Noctis,
        Theme::AuraDark,
        Theme::Houston,
        Theme::Lackluster,
        Theme::FleetDark,
        Theme::MelangeLight,
        Theme::BlulocoLight,
        Theme::NoctisLux,
        Theme::MinLight,
        Theme::MaterialLighter,
        Theme::HorizonLight,
        Theme::PencilLight,
        Theme::HighContrastDark,
        Theme::HighContrastLight,
    ];

    pub fn label(self) -> &'static str {
        meta(self).label
    }

    pub fn is_light(self) -> bool {
        meta(self).light
    }

    pub fn is_dark(self) -> bool {
        !self.is_light()
    }

    pub fn toggle_target(self) -> Theme {
        if self.is_light() {
            Theme::Dark
        } else {
            Theme::Light
        }
    }

    pub fn matches(self, query: &str, filter: ThemeFilter) -> bool {
        if !filter.accepts(self) {
            return false;
        }
        let query = fold_search(query);
        if query.is_empty() {
            return true;
        }
        folding_contains(self.label(), &query) || folding_contains(&format!("{self:?}"), &query)
    }

    pub fn filtered(query: &str, filter: ThemeFilter) -> Vec<Theme> {
        Self::ALL
            .iter()
            .copied()
            .filter(|theme| theme.matches(query, filter))
            .collect()
    }
}

fn fold_search(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars().flat_map(char::to_lowercase) {
        let folded = match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
            'è' | 'é' | 'ê' | 'ë' | 'ē' => 'e',
            'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ý' | 'ÿ' => 'y',
            other => other,
        };
        if folded.is_alphanumeric() {
            out.push(folded);
        }
    }
    out
}

fn folding_contains(haystack: &str, folded_query: &str) -> bool {
    fold_search(haystack).contains(folded_query)
}
