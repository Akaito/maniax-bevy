use bevy::prelude::*;

#[allow(unused)]
#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub foreground: Color,
    pub background: Color,
    pub cyan: Color,
    pub green: Color,
    pub orange: Color,
    pub pink: Color,
    pub purple: Color,
    pub red: Color,
    pub yellow: Color,
}

/// See: https://github.com/dracula/vim/blob/master/autoload/dracula.vim
pub const DRACULA: ThemePalette = ThemePalette {
    // #f8f8f2
    foreground: Color::srgb_u8(0xf8, 0xf8, 0xf2),
    // #282a36
    background: Color::srgb_u8(0x28, 0x2a, 0x36),
    // #8be9fd
    cyan: Color::srgb_u8(0x8b, 0xe9, 0xfd),
    // #50fa7b
    green: Color::srgb_u8(0x50, 0xfa, 0x7b),
    // #ffb86c
    orange: Color::srgb_u8(0xff, 0xb8, 0x6c),
    // #ff79c6
    pink: Color::srgb_u8(0xff, 0x79, 0xc6),
    // #bd93f9
    purple: Color::srgb_u8(0xbd, 0x93, 0xf9),
    // #ff5555
    red: Color::srgb_u8(0xff, 0x55, 0x55),
    // #f1fa8c
    yellow: Color::srgb_u8(0xf1, 0xfa, 0x8c),
};
