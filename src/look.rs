//! What the user chooses of the look: light or dark, and the accent colour. The same in Pressa, Stiva and RenameBot, but
//! for the accent that is the app's own, which stands first here and takes the place of the nearest one.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// As the rest of the desktop, and along with it when it changes.
    #[default]
    System,
    Light,
    Dark,
}

impl Mode {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// Whether the window is dark, on a system that is or is not.
    pub fn dark(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

/// The colour of what is chosen, pressed or to be pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Teal,
    Blue,
    Violet,
    Magenta,
    Red,
    Green,
    Graphite,
}

/// The same colour for each of its uses. Of two, the first is for the dark window and the second for the light one.
#[derive(Clone, Copy)]
pub struct Shades {
    /// Progress bar and outlines.
    pub line: u32,
    /// The main buttons, with white on them, and the same under the pointer.
    pub fill: u32,
    pub fill_hover: u32,
    /// Text.
    pub text: [u32; 2],
    /// Behind what is selected.
    pub dim: [u32; 2],
}

impl Accent {
    pub const ALL: [Self; 7] = [
        Self::Teal,
        Self::Blue,
        Self::Violet,
        Self::Magenta,
        Self::Red,
        Self::Green,
        Self::Graphite,
    ];

    pub const fn shades(self) -> Shades {
        let (line, fill, fill_hover, text, dim) = match self {
            // RenameBot's own: petrol blue.
            Self::Teal => (
                0x2f93ad,
                0x1e6f86,
                0x247c94,
                [0x86cde0, 0x19606f],
                [0x18323a, 0xd3ebf1],
            ),
            Self::Blue => (
                0x448ae0,
                0x265fa5,
                0x2e70c0,
                [0x98c5ff, 0x215593],
                [0x24364d, 0xdbeafd],
            ),
            Self::Violet => (
                0x9675e4,
                0x674ba4,
                0x7858c0,
                [0xc6b5fe, 0x5b4293],
                [0x37304b, 0xeae5fb],
            ),
            Self::Magenta => (
                0xd55f9d,
                0x96376a,
                0xaf427d,
                [0xfea0cd, 0x86315f],
                [0x472b38, 0xfae1eb],
            ),
            Self::Red => (
                0xe05f59,
                0x9f3735,
                0xb9423f,
                [0xfea7a0, 0x8e312f],
                [0x4a2b29, 0xfde1de],
            ),
            Self::Green => (
                0x529756,
                0x366e39,
                0x408144,
                [0x96d497, 0x2f6232],
                [0x253b26, 0xddeedd],
            ),
            Self::Graphite => (
                0x838993,
                0x5b6068,
                0x6b707a,
                [0xbcc2cc, 0x50555c],
                [0x333539, 0xe7e9ec],
            ),
        };
        Shades {
            line,
            fill,
            fill_hover,
            text,
            dim,
        }
    }
}
