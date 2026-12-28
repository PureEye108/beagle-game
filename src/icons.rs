//! Window icons, made from pictures the games draw themselves (see tools/icons.sh).
use macroquad::miniquad::conf::Icon;
macro_rules! icon {
    ($n:literal) => {
        Icon { small: *include_bytes!(concat!("../assets/", $n, "_16.rgba")), medium: *include_bytes!(concat!("../assets/", $n, "_32.rgba")), big: *include_bytes!(concat!("../assets/", $n, "_64.rgba")) }
    };
}
pub const BEAGLE: Icon = icon!("beagle");
