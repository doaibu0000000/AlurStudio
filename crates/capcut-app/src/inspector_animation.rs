//! CapCut 9.9-matched `Animation` inspector tab (`In | Out | Combo`).
//!
//! Renders the segmented sub-tab bar (`In`, `Out`, `Combo`), search box
//! (`People are searching Rock Vertically`), `1px` `#373737` divider, horizontally scrollable
//! category pill strip (`★`, `Trending`, `Basic`, `Light`, `Glitch`, `Mask`), the `★`
//! Favorites empty state (or favorited items), and the full scrollable 162-card
//! `Animation > In > Trending` 4-column grid.

use capcut_core::editor::{EditorPalette, TextAnimationPanelMetrics};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

const ANIM_SUB_TABS: [&str; 3] = ["In", "Out", "Combo"];
const ANIM_CAT_PILLS: [&str; 5] = ["Trending", "Basic", "Light", "Glitch", "Mask"];

#[derive(Clone, Copy, Debug)]
struct AnimCardSpec {
    label: &'static str,
    pro: bool,
    download: bool,
    /// Visual style seed for crisp non-stock procedural preview artwork:
    /// 0 = None (`∅`), 1 = alpine blue/red, 2 = dark dramatic, 3 = bright/white,
    /// 4 = purple/neon, 5 = warm/gold/fire, 6 = teal/ice/cyan, 7 = red/holiday.
    tone: u8,
}

/// All 162 CapCut 9.9 `Animation > In > Trending` cards (40 full rows + 2 cards).
const ANIM_IN_TRENDING_CARDS: [AnimCardSpec; 162] = [
    // Row 1
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Sticky Note", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Unfold & Fill", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Shake 3", pro: true, download: true, tone: 1 },
    // Row 2
    AnimCardSpec { label: "Tri-Di... Brush", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Fade In", pro: false, download: false, tone: 1 },
    AnimCardSpec { label: "Mini Zoom", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Flame...rcery", pro: true, download: true, tone: 5 },
    // Row 3
    AnimCardSpec { label: "Dust Settles", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Swing...Right", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Tetris Tears", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Snow Dash", pro: true, download: true, tone: 2 },
    // Row 4
    AnimCardSpec { label: "Micro...unnel", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Halftone Emo", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Color...lpool", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Jittery Stamp", pro: true, download: true, tone: 1 },
    // Row 5
    AnimCardSpec { label: "Quart...lding", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Liqui...wwipe", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Mono...torm", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Milk Splash", pro: true, download: true, tone: 3 },
    // Row 6
    AnimCardSpec { label: "Fan Blades", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Zoom 1", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Frame...udder", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Zoom In", pro: false, download: true, tone: 2 },
    // Row 7
    AnimCardSpec { label: "Xmas...mony", pro: false, download: true, tone: 7 },
    AnimCardSpec { label: "Click Open", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "3D Arcade", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Skew...ngle", pro: true, download: true, tone: 1 },
    // Row 8
    AnimCardSpec { label: "Fire Fall", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Zoom Out", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Robo... Cam", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Dual-f...e Flip", pro: true, download: true, tone: 2 },
    // Row 9
    AnimCardSpec { label: "Shove & Slam", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Negat...ution", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Whum...ener", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Retro ...e-in 2", pro: false, download: true, tone: 5 },
    // Row 10
    AnimCardSpec { label: "Bubble Lens", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Slow Wave", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Stage Lights", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Grain...pears", pro: true, download: true, tone: 1 },
    // Row 11
    AnimCardSpec { label: "Zoom 2", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Retro Fade-in", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Retro...space", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Page ...urled", pro: true, download: true, tone: 2 },
    // Row 12
    AnimCardSpec { label: "Flash In", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Rotat...ening", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Cross Open", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Spinn...ousel", pro: true, download: true, tone: 1 },
    // Row 13
    AnimCardSpec { label: "Refocusing", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Plus Boom", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Real Clapper", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Bonfire Split", pro: true, download: true, tone: 1 },
    // Row 14
    AnimCardSpec { label: "White Buzz", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Unfold", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Unfol...ankie", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Black Hole", pro: true, download: true, tone: 3 },
    // Row 15
    AnimCardSpec { label: "Skele...ldown", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Holid...ard 2", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Star Magic", pro: false, download: true, tone: 4 },
    AnimCardSpec { label: "Backlight", pro: true, download: true, tone: 2 },
    // Row 16
    AnimCardSpec { label: "Rotar...ander", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Countdown 1", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Rock ...cally", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Screen Wipe", pro: true, download: true, tone: 2 },
    // Row 17
    AnimCardSpec { label: "Glitt...eveal", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Splash In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Ripple", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Digital Dive", pro: true, download: true, tone: 5 },
    // Row 18
    AnimCardSpec { label: "Focus", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Cloni...Shots", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Trave...azine", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Puzzle", pro: true, download: true, tone: 2 },
    // Row 19
    AnimCardSpec { label: "Party Flashes", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Snapshots", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Smoke", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Blur Glitche", pro: true, download: true, tone: 2 },
    // Row 20
    AnimCardSpec { label: "Kira Magic", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Magic...ube 3", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Bigb...hock", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Pulsi...Zooms", pro: true, download: true, tone: 1 },
    // Row 21
    AnimCardSpec { label: "Dropl...eveal", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "TV On", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Foreg... Zoom", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Search Page", pro: true, download: true, tone: 3 },
    // Row 22
    AnimCardSpec { label: "Heart ...ticles", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Flashy Focus", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Slide Right", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Dotted In", pro: true, download: true, tone: 2 },
    // Row 23
    AnimCardSpec { label: "Line Wiper", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "3D TV Zoom", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Energy Boom", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Fairy...Unzip", pro: false, download: true, tone: 5 },
    // Row 24
    AnimCardSpec { label: "Wisping In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Energ...ipple", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Icy Sequin", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Slide Left", pro: false, download: true, tone: 2 },
    // Row 25
    AnimCardSpec { label: "Splas...beams", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Airpl...ode 2", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Gameb...Intro", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Inkdrop Wash", pro: false, download: true, tone: 2 },
    // Row 26
    AnimCardSpec { label: "Light...ieces", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Spinn...phere", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Twink...roids", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Irregu...Slices", pro: true, download: true, tone: 5 },
    // Row 27
    AnimCardSpec { label: "Frosty Reveal", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Cyber Boom", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Gathe...teors", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Creep...tains", pro: true, download: true, tone: 6 },
    // Row 28
    AnimCardSpec { label: "Giftpa...r Tear", pro: true, download: true, tone: 7 },
    AnimCardSpec { label: "Frost Power 2", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Tile Assembly", pro: false, download: true, tone: 3 },
    AnimCardSpec { label: "3D Spin", pro: true, download: true, tone: 1 },
    // Row 29
    AnimCardSpec { label: "Anime Punch", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Gold...moke", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Golde...flies", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Twist...unnel", pro: true, download: true, tone: 3 },
    // Row 30
    AnimCardSpec { label: "Dust Fuzz", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Blinking In", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Irides... Slime", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Eyes Open", pro: true, download: true, tone: 2 },
    // Row 31
    AnimCardSpec { label: "Unfro...ipple", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Laser Katana", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Drago...under", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Pump...atch", pro: true, download: true, tone: 5 },
    // Row 32
    AnimCardSpec { label: "Crunch Open", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Frost Spikes", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Spoo...Zoom", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Hallo... Land", pro: true, download: true, tone: 5 },
    // Row 33
    AnimCardSpec { label: "White Strobe", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Dot Portal", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Bright Stains", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Eroding In", pro: false, download: true, tone: 2 },
    // Row 34
    AnimCardSpec { label: "Fairy Dust", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Envelope", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Waterdrop", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Mirror...ithole", pro: true, download: true, tone: 2 },
    // Row 35
    AnimCardSpec { label: "Fast Carousel", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Smoky...ctric", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Spark...rance", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Colla...ppear", pro: true, download: true, tone: 4 },
    // Row 36
    AnimCardSpec { label: "Stagelight In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Flip Up", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Stand Zoom", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Turbulence III", pro: true, download: true, tone: 1 },
    // Row 37
    AnimCardSpec { label: "Chris...onder", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Skyroc... Trail", pro: true, download: true, tone: 7 },
    AnimCardSpec { label: "Super...ounce", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Maple Leaf", pro: true, download: true, tone: 2 },
    // Row 38
    AnimCardSpec { label: "Color Flow", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Glaring Fling", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Red Lens", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Newspaper In", pro: true, download: true, tone: 5 },
    // Row 39
    AnimCardSpec { label: "Wind...erge", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Till 2026", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "TV On", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Dream...Twirl", pro: true, download: true, tone: 2 },
    // Row 40
    AnimCardSpec { label: "BigBang Eye", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Alien Portal", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Caro...Zoom", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Zombie Park", pro: true, download: true, tone: 6 },
    // Row 41
    AnimCardSpec { label: "Christ...rprise", pro: true, download: true, tone: 7 },
    AnimCardSpec { label: "Venom...lat 2", pro: true, download: true, tone: 2 },
];

/// All 179 CapCut 9.9 `Animation > In > Basic` cards (44 full rows + 3 cards).
const ANIM_IN_BASIC_CARDS: [AnimCardSpec; 179] = [
    // Row 1
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Blurry Push", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Flicker Shut", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Scoot...de In", pro: true, download: true, tone: 2 },
    // Row 2
    AnimCardSpec { label: "Stret...ade-O", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Fade In", pro: false, download: false, tone: 1 },
    AnimCardSpec { label: "Contour Peel", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Taped...to In", pro: true, download: true, tone: 2 },
    // Row 3
    AnimCardSpec { label: "Gold ...Build", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Closer BW", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Light Wave", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Mirror...ltiply", pro: true, download: true, tone: 1 },
    // Row 4
    AnimCardSpec { label: "Barred Flash", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Noir", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Fade Zoom", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Ink Roll-In", pro: true, download: true, tone: 3 },
    // Row 5
    AnimCardSpec { label: "Flow...pand", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Photo...lapse", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Snow ...Close", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Quart...ack-O", pro: true, download: true, tone: 5 },
    // Row 6
    AnimCardSpec { label: "Elastic Whirl", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Untwist", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Gift ... Drop", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Metal... Zoom", pro: false, download: true, tone: 4 },
    // Row 7
    AnimCardSpec { label: "Stagg... Exit", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Block...e OUT", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Dog ...warm", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Apple", pro: true, download: true, tone: 2 },
    // Row 8
    AnimCardSpec { label: "Verti...xpand", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Film ...p-Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Polar...Chase", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Clap...oard", pro: true, download: true, tone: 2 },
    // Row 9
    AnimCardSpec { label: "Polaroid Line", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Quarter Blink", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Vertical Buzz", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Carto...op In", pro: false, download: true, tone: 1 },
    // Row 10
    AnimCardSpec { label: "TV Fr...eveal", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Memory Drag", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Strip...weave", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Wave Reveal", pro: true, download: true, tone: 1 },
    // Row 11
    AnimCardSpec { label: "BW Sheen", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Grid Snap", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Photo... Spin", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Slant...Merge", pro: true, download: true, tone: 2 },
    // Row 12
    AnimCardSpec { label: "Quest... Mark", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Smudge Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Circle Wipe-I", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Splash Blur-I", pro: false, download: true, tone: 2 },
    // Row 13
    AnimCardSpec { label: "Pixelate", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Circu...olumn", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Slant...nlace", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Paper Flatten", pro: false, download: true, tone: 2 },
    // Row 14
    AnimCardSpec { label: "Panel...eak-O", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Scene...ening", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "RGB ...down", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Ripple Focus", pro: false, download: true, tone: 1 },
    // Row 15
    AnimCardSpec { label: "Frame...om In", pro: false, download: true, tone: 3 },
    AnimCardSpec { label: "Posse... Blur", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Zoom ...ap-In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Quadrant In", pro: true, download: true, tone: 2 },
    // Row 16
    AnimCardSpec { label: "Gift Tag Drop", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Cent...pand", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Glass Pump", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Recolor Ring", pro: true, download: true, tone: 2 },
    // Row 17
    AnimCardSpec { label: "Ballo...xpand", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Hallo...Hue-I", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Spin ...m Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Popcorn Pop", pro: false, download: true, tone: 2 },
    // Row 18
    AnimCardSpec { label: "Panel ...o Flip", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Dog Z...m Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Noise Wave", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Came...pand", pro: true, download: true, tone: 2 },
    // Row 19
    AnimCardSpec { label: "Spiral Unroll", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Dark ...e Out", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Flip & Zoom", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Fit In", pro: true, download: true, tone: 2 },
    // Row 20
    AnimCardSpec { label: "Stretch Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Candy...piral", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "4-cut Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Liquid Spray", pro: false, download: true, tone: 5 },
    // Row 21
    AnimCardSpec { label: "Neon ...Flash", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Phant... Pump", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Tile Swing", pro: true, download: true, tone: 7 },
    AnimCardSpec { label: "LED Dim-Out", pro: true, download: true, tone: 5 },
    // Row 22
    AnimCardSpec { label: "Adjust Grid", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Spiral...llapse", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Class...ening", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Knit ... Wipe", pro: true, download: true, tone: 2 },
    // Row 23
    AnimCardSpec { label: "Witch...ipe-O", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Fabric Waves", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Stripe Wipe", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Forceful Pull", pro: true, download: true, tone: 1 },
    // Row 24
    AnimCardSpec { label: "Panel Turn", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Polar...Scale", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Spin Twinkle", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Row Slide", pro: false, download: true, tone: 2 },
    // Row 25
    AnimCardSpec { label: "Cube ...e-Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Line Wiper", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Wavy Puzzle", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Diamo... Join", pro: false, download: true, tone: 2 },
    // Row 26
    AnimCardSpec { label: "Snow Shrink", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Spiral...ibrato", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Flame...n Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Gift B...Shrink", pro: true, download: true, tone: 5 },
    // Row 27
    AnimCardSpec { label: "Panel Lift", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Grid ...l Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Pixel Resolve", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Blazi...Wings", pro: true, download: true, tone: 2 },
    // Row 28
    AnimCardSpec { label: "Skele...ortex", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Shut Down 2", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Tile Fall", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Circle Close", pro: false, download: true, tone: 5 },
    // Row 29
    AnimCardSpec { label: "Zoom 1", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Glitter Shape", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Petal Open", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Race Lanes", pro: false, download: true, tone: 3 },
    // Row 30
    AnimCardSpec { label: "Panel Splice", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Flight Pass-I", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Grid Lines", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Echo Slide-O", pro: true, download: true, tone: 5 },
    // Row 31
    AnimCardSpec { label: "Image Shrink", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Tile Shrink", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Panel Fusion", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Diamo...rid-O", pro: true, download: true, tone: 5 },
    // Row 32
    AnimCardSpec { label: "Kaleido In", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Chimn... Drop", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Stabilize", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Prism Slide", pro: true, download: true, tone: 1 },
    // Row 33
    AnimCardSpec { label: "Shutter Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Stret...nfold", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Gem System", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Tree Sketch", pro: true, download: true, tone: 2 },
    // Row 34
    AnimCardSpec { label: "Dust Blown-O", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Arc Unroll", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Glitter Circles", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Vampi...ape-I", pro: true, download: true, tone: 7 },
    // Row 35
    AnimCardSpec { label: "Strip Lock-I", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Daze ...und-I", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Cent...Zoom", pro: false, download: true, tone: 7 },
    AnimCardSpec { label: "Gathe...quare", pro: true, download: true, tone: 2 },
    // Row 36
    AnimCardSpec { label: "Old Film-Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Slant...rid-I", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Lens ... Warp", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Umbr...Drop", pro: false, download: true, tone: 2 },
    // Row 37
    AnimCardSpec { label: "Sand ... Fade", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Jagg...erge", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Border Split", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Echo ...p-Out", pro: true, download: true, tone: 5 },
    // Row 38
    AnimCardSpec { label: "Fade In", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Rippl...lines", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Cyan...loom", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Cam Focus", pro: true, download: true, tone: 1 },
    // Row 39
    AnimCardSpec { label: "Fan M...ement", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Un-vignette", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Rotar...ander", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Prism Expand", pro: false, download: true, tone: 2 },
    // Row 40
    AnimCardSpec { label: "Slant... Wipe", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Brush Reveal", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Clock...an-In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Shake Slide", pro: true, download: true, tone: 1 },
    // Row 41
    AnimCardSpec { label: "Vigne...Pulse", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Glitch Stripe", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Fit to Frame", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Scroll up", pro: true, download: true, tone: 1 },
    // Row 42
    AnimCardSpec { label: "Photo Stack", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Waking Up", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Slice Stretch", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Zoom Shift", pro: true, download: true, tone: 2 },
    // Row 43
    AnimCardSpec { label: "Swing...Right", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Corn...om 2", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Trio Zoom-In", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Snow ...ption", pro: false, download: true, tone: 5 },
    // Row 44
    AnimCardSpec { label: "Ball Leap-In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Yello... Fuzz", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Peel Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Chosen Copy", pro: false, download: true, tone: 2 },
    // Row 45
    AnimCardSpec { label: "Stepp...litch", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Spin Zoom", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Spin Blur", pro: true, download: true, tone: 1 },
];

const ANIM_OUT_CARDS: &[AnimCardSpec] = &[
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Fade Out", pro: false, download: false, tone: 5 },
    AnimCardSpec { label: "Zoom Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Slide Left", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Slide Right", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Slide Up", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Slide Down", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Wipe Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Flip Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Swing Bottom", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Black Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Flash Out", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Shutter Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Blur Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Shrink Out", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Roll Out", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Split Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Spiral Out", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Curtain Close", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Dust Blown-O", pro: false, download: true, tone: 5 },
];

const ANIM_COMBO_CARDS: &[AnimCardSpec] = &[
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Pendulum 1", pro: false, download: false, tone: 1 },
    AnimCardSpec { label: "Pendulum 2", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Zoom 1", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Zoom 2", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Bounce 1", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Bounce 2", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Distort Left", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Distort Right", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Flip 1", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Wobble", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Stretch", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Train 1", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Train 2", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Spin 1", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Spin 2", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Crystal 1", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Kaleidoscope", pro: true, download: true, tone: 7 },
    AnimCardSpec { label: "Glitch Split", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Bisect 1", pro: false, download: true, tone: 2 },
];

const ANIM_LIGHT_CARDS: &[AnimCardSpec] = &[
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Cyan Bloom", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Pink Leak", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Warm Flare", pro: true, download: true, tone: 7 },
    AnimCardSpec { label: "Halo Flash", pro: false, download: true, tone: 6 },
    AnimCardSpec { label: "Neon Flicker", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Prism Glow", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Sunburst Sweep", pro: false, download: true, tone: 7 },
    AnimCardSpec { label: "Starlight", pro: true, download: true, tone: 6 },
    AnimCardSpec { label: "Soft Strobe", pro: false, download: true, tone: 1 },
    AnimCardSpec { label: "Aurora Sweep", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Flash Out", pro: false, download: true, tone: 6 },
];

const ANIM_GLITCH_CARDS: &[AnimCardSpec] = &[
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Glitch Slide", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Glitch Noise", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "RGB Slice", pro: false, download: true, tone: 3 },
    AnimCardSpec { label: "Stepped Glitch", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Chrom...Break", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Signal Drop", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "VHS Jitter", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "TV Static", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Glitch Stripe", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "CRT Scan", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Error Pop", pro: true, download: true, tone: 4 },
];

const ANIM_MASK_CARDS: &[AnimCardSpec] = &[
    AnimCardSpec { label: "None", pro: false, download: false, tone: 0 },
    AnimCardSpec { label: "Circle Open", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Circle Close", pro: false, download: true, tone: 5 },
    AnimCardSpec { label: "Diagonal Wipe", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Vertical Open", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Horizon Open", pro: false, download: true, tone: 2 },
    AnimCardSpec { label: "Diamond Open", pro: true, download: true, tone: 3 },
    AnimCardSpec { label: "Heart Reveal", pro: true, download: true, tone: 4 },
    AnimCardSpec { label: "Split Screen", pro: true, download: true, tone: 5 },
    AnimCardSpec { label: "Film Curtain", pro: true, download: true, tone: 1 },
    AnimCardSpec { label: "Shutter In", pro: true, download: true, tone: 2 },
    AnimCardSpec { label: "Blinds Open", pro: false, download: true, tone: 2 },
];

/// Renders CapCut 9.9 `Animation` inspector body inside `body_rect`.
pub fn render_animation_inspector_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let sub_id = egui::Id::NULL.with("ed_anim_sub_tab");
    let cat_id = egui::Id::NULL.with("ed_anim_cat_idx");
    let pill_scroll_id = egui::Id::NULL.with("ed_anim_pill_scroll_x");
    let grid_scroll_id = egui::Id::NULL.with("ed_anim_grid_scroll_y");
    let sel_id = egui::Id::NULL.with("ed_anim_selected_idx");
    let fav_id = egui::Id::NULL.with("ed_anim_favorites");
    let search_id = egui::Id::NULL.with("ed_anim_search_query");
    let dur_id = egui::Id::NULL.with("ed_anim_duration_secs");

    let mut active_sub = ui.ctx().data(|d| d.get_temp::<usize>(sub_id)).unwrap_or(0);
    let mut active_cat = ui.ctx().data(|d| d.get_temp::<usize>(cat_id)).unwrap_or(0); // 0 = ★
    let mut pill_scroll_x = ui.ctx().data(|d| d.get_temp::<f32>(pill_scroll_id)).unwrap_or(0.0);
    let mut grid_scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(grid_scroll_id)).unwrap_or(0.0);
    let mut selected_idx = ui.ctx().data(|d| d.get_temp::<(usize, usize)>(sel_id)).unwrap_or((1, 0));
    let mut favorites = ui.ctx().data(|d| d.get_temp::<Vec<(usize, usize)>>(fav_id)).unwrap_or_default();
    let mut search_query = ui.ctx().data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();
    let mut anim_duration = ui.ctx().data(|d| d.get_temp::<f32>(dur_id)).unwrap_or(0.5);

    let left_x = (body_rect.min.x + 12.0).round();
    let right_x = (body_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);

    // 1. Segmented sub-tab pill bar: `In | Out | Combo`.
    let seg_rect = Rect::from_min_size(
        Pos2::new(left_x, (body_rect.min.y + 10.0).round()),
        Vec2::new(content_w, 26.0),
    );
    let seg_bg = Color32::from_rgb(0x1D, 0x1D, 0x1F);
    ui.painter().rect_filled(seg_rect, CornerRadius::same(5), seg_bg);
    let cell_w = seg_rect.width() / (ANIM_SUB_TABS.len() as f32);
    for (i, &lbl) in ANIM_SUB_TABS.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(seg_rect.min.x + (i as f32) * cell_w, seg_rect.min.y),
            Vec2::new(cell_w, seg_rect.height()),
        );
        let resp = ui.interact(cell, egui::Id::NULL.with(("ed_anim_sub", i)), Sense::click());
        let active = active_sub == i;
        let cbg = if active {
            let fill = Color32::from_rgb(0x38, 0x38, 0x3C);
            ui.painter().rect_filled(cell.shrink(2.0), CornerRadius::same(4), fill);
            fill
        } else {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            seg_bg
        };
        let fg = if active || resp.hovered() {
            rgb(EditorPalette::TEXT_PRIMARY)
        } else {
            Color32::from_rgb(0xB8, 0xB8, 0xC0)
        };
        cleartype_text.paint_center_w(
            ui,
            cell.center().round(),
            lbl,
            11.0,
            if active { CtWeight::Medium } else { CtWeight::Regular },
            fg,
            cbg,
        );
        if resp.clicked() && active_sub != i {
            active_sub = i;
            grid_scroll_y = 0.0;
            ui.ctx().data_mut(|d| {
                d.insert_temp(sub_id, active_sub);
                d.insert_temp(grid_scroll_id, 0.0_f32);
            });
        }
    }

    // 2. Search input box (`People are searching Rock Vertically`).
    let mut y = (seg_rect.max.y + 12.0).round();
    let s_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 26.0));
    let s_bg = Color32::from_rgb(0x1E, 0x1E, 0x20);
    ui.painter().rect(
        s_rect,
        CornerRadius::same(4),
        s_bg,
        Stroke::new(1.0, Color32::from_rgb(0x38, 0x38, 0x3C)),
        egui::StrokeKind::Inside,
    );
    ui.painter().image(
        editor_icons.media_bar_search.id(),
        Rect::from_min_size(
            Pos2::new((s_rect.min.x + 7.0).round(), (s_rect.center().y - 7.0).round()),
            Vec2::splat(14.0),
        ),
        uv,
        Color32::from_rgb(0x78, 0x78, 0x7E),
    );
    let has_query = !search_query.is_empty();
    let clear_reserve = if has_query { 22.0 } else { 6.0 };
    let input_rect = Rect::from_min_max(
        Pos2::new((s_rect.min.x + 25.0).round(), s_rect.min.y + 2.0),
        Pos2::new((s_rect.max.x - clear_reserve).round(), s_rect.max.y - 2.0),
    );
    let prev_query = search_query.clone();
    ui.scope_builder(egui::UiBuilder::new().max_rect(input_rect), |ui| {
        ui.centered_and_justified(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut search_query)
                    .id(egui::Id::NULL.with("ed_anim_search_edit"))
                    .frame(egui::Frame::NONE)
                    .font(egui::FontId::proportional(10.5))
                    .text_color(Color32::from_rgb(0xEA, 0xEC, 0xF0))
                    .hint_text(
                        egui::RichText::new("People are searching Rock Vertically")
                            .color(Color32::from_rgb(0x7E, 0x7E, 0x84))
                            .size(10.5),
                    ),
            );
        });
    });
    if has_query {
        let clear_r = Rect::from_center_size(
            Pos2::new(s_rect.max.x - 11.0, s_rect.center().y),
            Vec2::splat(14.0),
        );
        let clear_resp = ui.interact(clear_r, egui::Id::NULL.with("ed_anim_search_clear"), Sense::click());
        if clear_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let xc = clear_r.center();
        let stroke = Stroke::new(
            1.2,
            if clear_resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0x9A, 0x9A, 0xA2)
            },
        );
        ui.painter().line_segment([xc + Vec2::new(-3.0, -3.0), xc + Vec2::new(3.0, 3.0)], stroke);
        ui.painter().line_segment([xc + Vec2::new(3.0, -3.0), xc + Vec2::new(-3.0, 3.0)], stroke);
        if clear_resp.clicked() {
            search_query.clear();
        }
    }
    if search_query != prev_query {
        grid_scroll_y = 0.0;
        ui.ctx().data_mut(|d| {
            d.insert_temp(search_id, search_query.clone());
            d.insert_temp(grid_scroll_id, 0.0_f32);
        });
    }
    y += 40.0;

    // 3. `1px` `#373737` divider.
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x37, 0x37, 0x37),
    );
    y += 14.0;

    // 4. Horizontally scrollable category pill strip (`★`, `Trending`, `Basic`, `Light`, `Glitch`, `Mask`).
    let strip_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 26.0));
    let mut total_pills_w = 34.0 + 8.0;
    let mut widths = [0.0f32; 5];
    for (i, &lbl) in ANIM_CAT_PILLS.iter().enumerate() {
        let tw = cleartype_text.measure_width(ui, lbl, 10.5, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x3A, 0x3A, 0x3E));
        widths[i] = (tw + 22.0).round();
        total_pills_w += widths[i] + 8.0;
    }
    let max_pill_scroll = (total_pills_w - strip_rect.width()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| strip_rect.contains(p))) {
        let dx = ui.input(|i| i.smooth_scroll_delta.x - i.smooth_scroll_delta.y);
        if dx.abs() > 0.1 {
            pill_scroll_x = (pill_scroll_x + dx).clamp(0.0, max_pill_scroll);
        }
    }
    pill_scroll_x = pill_scroll_x.clamp(0.0, max_pill_scroll);
    ui.ctx().data_mut(|d| d.insert_temp(pill_scroll_id, pill_scroll_x));

    ui.scope_builder(egui::UiBuilder::new().max_rect(strip_rect), |ui| {
        ui.set_clip_rect(strip_rect);
        let mut px = (strip_rect.min.x - pill_scroll_x).round();

        let star_r = Rect::from_min_size(Pos2::new(px, strip_rect.min.y + 1.0), Vec2::new(34.0, 24.0));
        let s_hit = star_r.intersect(strip_rect);
        if s_hit.is_positive() {
            let r = ui.interact(s_hit, egui::Id::NULL.with("ed_anim_cat_star"), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() && active_cat != 0 {
                active_cat = 0;
                grid_scroll_y = 0.0;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(cat_id, active_cat);
                    d.insert_temp(grid_scroll_id, 0.0_f32);
                });
            }
        }
        let s_active = active_cat == 0;
        let s_bg = if s_active { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
        ui.painter().rect_filled(star_r, CornerRadius::same(12), s_bg);
        paint_filled_star(
            ui.painter(),
            star_r.center(),
            5.2,
            2.3,
            if s_active { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) },
        );
        px += star_r.width() + 8.0;

        for (i, &lbl) in ANIM_CAT_PILLS.iter().enumerate() {
            let pr = Rect::from_min_size(Pos2::new(px.round(), strip_rect.min.y + 1.0), Vec2::new(widths[i], 24.0));
            let hit = pr.intersect(strip_rect);
            if hit.is_positive() {
                let r = ui.interact(hit, egui::Id::NULL.with(("ed_anim_cat_p", i)), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() && active_cat != i + 1 {
                    active_cat = i + 1;
                    grid_scroll_y = 0.0;
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(cat_id, active_cat);
                        d.insert_temp(grid_scroll_id, 0.0_f32);
                    });
                }
            }
            let active = active_cat == i + 1;
            let bg = if active { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
            let fg = if active { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) };
            ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
            cleartype_text.paint_center_w(ui, pr.center().round(), lbl, 10.5, CtWeight::Medium, fg, bg);
            px += pr.width() + 8.0;
        }
    });

    // 5. Scrollable body area below category pills (+ bottom Duration bar when active).
    let show_duration_bar = selected_idx.1 != 0;
    let bottom_reserve = if show_duration_bar { 38.0 } else { 4.0 };
    let grid_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, strip_rect.max.y + 8.0),
        Pos2::new(body_rect.max.x, (body_rect.max.y - bottom_reserve).max(strip_rect.max.y + 8.0)),
    );

    if active_cat == 0 && favorites.is_empty() {
        let empty_cy = (grid_rect.min.y + 48.0).min(grid_rect.max.y - 34.0);
        let cx = body_rect.center().x.round();
        let icon_c = Color32::from_rgb(0x5E, 0x5E, 0x62);
        let box_r = Rect::from_center_size(Pos2::new(cx, empty_cy - 10.0), Vec2::new(26.0, 20.0));
        ui.painter().rect_stroke(box_r, CornerRadius::same(4), Stroke::new(1.5, icon_c), egui::StrokeKind::Inside);
        ui.painter().line_segment(
            [Pos2::new(box_r.min.x + 1.0, box_r.min.y + 6.0), Pos2::new(box_r.max.x - 1.0, box_r.min.y + 6.0)],
            Stroke::new(1.3, icon_c),
        );
        paint_filled_star(ui.painter(), Pos2::new(cx, box_r.min.y + 13.0), 3.4, 1.5, icon_c);
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(cx, (box_r.max.y + 18.0).round()),
            "No favorites yet",
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x88, 0x88, 0x90),
            panel_bg,
        );
        return;
    }

    let entries = filter_video_anim_entries(active_sub, active_cat, &favorites, &search_query);
    let query_needle = search_query.trim();

    if entries.is_empty() {
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(body_rect.center().x.round(), (grid_rect.min.y + 42.0).round()),
            if query_needle.is_empty() { "No animations loaded" } else { "No animations found" },
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x7E, 0x7E, 0x84),
            panel_bg,
        );
        return;
    }

    let cols = 4usize;
    let gap_x = 10.0;
    let gap_y = 10.0;
    let tile_sz = ((content_w - (cols as f32 - 1.0) * gap_x) / cols as f32).floor().clamp(44.0, 62.0);
    let row_h = tile_sz + 18.0;
    let rows = entries.len().div_ceil(cols);
    let total_h = 4.0 + (rows as f32) * row_h + (rows.saturating_sub(1) as f32) * gap_y + 14.0;
    let max_scroll = (total_h - grid_rect.height()).max(0.0);

    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| grid_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            grid_scroll_y = (grid_scroll_y - dy).clamp(0.0, max_scroll);
        }
    }
    grid_scroll_y = grid_scroll_y.clamp(0.0, max_scroll);
    ui.ctx().data_mut(|d| d.insert_temp(grid_scroll_id, grid_scroll_y));

    let total_grid_w = cols as f32 * tile_sz + (cols as f32 - 1.0) * gap_x;
    let gx0 = (left_x + ((content_w - total_grid_w) * 0.5).max(0.0)).round();

    ui.scope_builder(egui::UiBuilder::new().max_rect(grid_rect), |ui| {
        ui.set_clip_rect(grid_rect);
        for (pos_i, &(cat_key, card_idx)) in entries.iter().enumerate() {
            let Some(item) = resolve_video_anim_spec(cat_key, card_idx) else {
                continue;
            };
            let entry = (cat_key, card_idx);
            let row = pos_i / cols;
            let col = pos_i % cols;
            let tx = (gx0 + (col as f32) * (tile_sz + gap_x)).round();
            let ty = (grid_rect.min.y + 4.0 - grid_scroll_y + (row as f32) * (row_h + gap_y)).round();
            if ty + row_h < grid_rect.min.y - 8.0 || ty > grid_rect.max.y + 8.0 {
                continue;
            }
            let tile = Rect::from_min_size(Pos2::new(tx, ty), Vec2::splat(tile_sz));

            // Star button hitbox (bottom-right, left of download if present).
            let star_cx = if item.download { tile.max.x - 26.5 } else { tile.max.x - 10.5 };
            let star_cy = tile.max.y - 10.5;
            let star_btn = Rect::from_center_size(Pos2::new(star_cx, star_cy), Vec2::splat(14.0));
            let mut star_clicked = false;
            if item.tone != 0 {
                let sh = star_btn.intersect(grid_rect);
                if sh.is_positive() {
                    let sr = ui.interact(sh, egui::Id::NULL.with(("ed_anim_fav", cat_key, card_idx)), Sense::click());
                    if sr.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if sr.clicked() {
                        star_clicked = true;
                        if let Some(p) = favorites.iter().position(|&x| x == entry) {
                            favorites.remove(p);
                        } else {
                            favorites.push(entry);
                        }
                        ui.ctx().data_mut(|d| d.insert_temp(fav_id, favorites.clone()));
                    }
                }
            }

            let tile_hit = tile.intersect(grid_rect);
            if !star_clicked && tile_hit.is_positive() {
                let tr = ui.interact(tile_hit, egui::Id::NULL.with(("ed_anim_tile", cat_key, card_idx)), Sense::click());
                if tr.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if tr.clicked() {
                    selected_idx = entry;
                    ui.ctx().data_mut(|d| d.insert_temp(sel_id, selected_idx));
                }
            }

            if item.tone == 0 {
                ui.painter().rect_filled(
                    tile,
                    CornerRadius::same(TextAnimationPanelMetrics::CARD_CORNER_RADIUS),
                    Color32::from_rgb(0x25, 0x25, 0x29),
                );
                let cc = tile.center();
                let rad = 10.5;
                let st = Stroke::new(1.5, Color32::from_rgb(0xA4, 0xA4, 0xAE));
                ui.painter().circle_stroke(cc, rad, st);
                let d = rad * std::f32::consts::FRAC_1_SQRT_2;
                ui.painter().line_segment([Pos2::new(cc.x - d, cc.y - d), Pos2::new(cc.x + d, cc.y + d)], st);
            } else {
                paint_anim_preview_tile(ui.painter(), tile, item.tone, card_idx);
                if item.pro {
                    ui.painter().image(
                        editor_icons.proj_vip_diamond.id(),
                        Rect::from_min_size(Pos2::new(tile.min.x + 4.0, tile.min.y + 4.0), Vec2::splat(12.0)),
                        uv,
                        Color32::WHITE,
                    );
                }
                // Favorite star badge.
                let is_fav = favorites.contains(&entry);
                let badge_r = TextAnimationPanelMetrics::BADGE_CIRCLE_SIZE * 0.5;
                ui.painter().circle_filled(Pos2::new(star_cx, star_cy), badge_r, Color32::from_rgba_unmultiplied(0x14, 0x14, 0x16, 178));
                if is_fav {
                    paint_filled_star(ui.painter(), Pos2::new(star_cx, star_cy), 4.0, 1.8, Color32::from_rgb(0xF6, 0xCC, 0x2A));
                } else {
                    paint_star_outline(ui.painter(), Pos2::new(star_cx, star_cy), 3.8, 1.7, Color32::from_rgb(0xE8, 0xE8, 0xEC));
                }
                // Download badge.
                if item.download {
                    paint_download_badge(ui.painter(), Pos2::new(tile.max.x - 10.5, star_cy));
                }
            }

            if selected_idx == entry {
                ui.painter().rect_stroke(
                    tile,
                    CornerRadius::same(TextAnimationPanelMetrics::CARD_CORNER_RADIUS),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    egui::StrokeKind::Inside,
                );
            }

            let lbl_fg = if selected_idx == entry {
                Color32::WHITE
            } else {
                rgb(EditorPalette::TEXT_SECONDARY)
            };
            let fitted = fit_video_anim_label(ui, cleartype_text, item.label, 9.5, tile_sz + 4.0, lbl_fg, panel_bg);
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(tile.center().x.round(), (tile.max.y + 9.0).round()),
                &fitted,
                9.5,
                CtWeight::Regular,
                lbl_fg,
                panel_bg,
            );
        }

        if max_scroll > 0.5 && grid_scroll_y < max_scroll - 1.0 {
            let fade_h = 12.0;
            let bands = 6;
            for b in 0..bands {
                let frac = (b as f32 + 1.0) / (bands as f32);
                let y0 = grid_rect.max.y - fade_h * (1.0 - b as f32 / bands as f32);
                let y1 = grid_rect.max.y - fade_h * (1.0 - (b as f32 + 1.0) / bands as f32);
                ui.painter().rect_filled(
                    Rect::from_min_max(Pos2::new(grid_rect.min.x, y0), Pos2::new(grid_rect.max.x - 8.0, y1)),
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(panel_bg.r(), panel_bg.g(), panel_bg.b(), (frac * 185.0) as u8),
                );
            }
        }

        // Floating right-edge overlay scrollbar when content overflows.
        if max_scroll > 0.5 {
            let track_h = (grid_rect.height() - 16.0).max(20.0);
            let ratio = (grid_rect.height() / total_h).clamp(0.08, 0.9);
            let thumb_h = (track_h * ratio).max(26.0);
            let t = (grid_scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = grid_rect.min.y + 8.0 + t * (track_h - thumb_h);
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(grid_rect.max.x - 5.5, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 76),
            );
        }
    });

    if show_duration_bar {
        let dur_y = (body_rect.max.y - 34.0).round();
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(left_x, dur_y), Vec2::new(content_w, 1.0)),
            CornerRadius::ZERO,
            Color32::from_rgb(0x2D, 0x2D, 0x32),
        );
        let bar_r = Rect::from_min_size(Pos2::new(left_x, dur_y + 4.0), Vec2::new(content_w, 28.0));
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(bar_r.min.x, bar_r.center().y.round()),
            "Duration",
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0xC8, 0xC8, 0xD0),
            panel_bg,
        );
        let val_r = Rect::from_min_size(
            Pos2::new((bar_r.max.x - 34.0).round(), (bar_r.center().y - 9.0).round()),
            Vec2::new(34.0, 18.0),
        );
        let val_bg = Color32::from_rgb(0x1E, 0x1E, 0x22);
        ui.painter().rect_filled(val_r, CornerRadius::same(4), val_bg);
        let slider_r = Rect::from_min_max(
            Pos2::new((bar_r.min.x + 56.0).round(), bar_r.center().y - 7.0),
            Pos2::new((val_r.min.x - 6.0).round(), bar_r.center().y + 7.0),
        );
        let sl_resp = ui.interact(slider_r, egui::Id::NULL.with("ed_anim_dur_slider"), Sense::click_and_drag());
        if sl_resp.hovered() || sl_resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if (sl_resp.clicked() || sl_resp.dragged())
            && let Some(pos) = sl_resp.interact_pointer_pos()
        {
            let norm = ((pos.x - slider_r.min.x) / slider_r.width().max(1.0)).clamp(0.0, 1.0);
            anim_duration = (((0.1 + norm * 4.9) * 10.0).round() / 10.0).clamp(0.1, 5.0);
            ui.ctx().data_mut(|d| d.insert_temp(dur_id, anim_duration));
        }
        let val_txt = format!("{anim_duration:.1}s");
        cleartype_text.paint_center_w(
            ui,
            val_r.center(),
            &val_txt,
            10.5,
            CtWeight::Medium,
            Color32::from_rgb(0xE8, 0xE8, 0xEE),
            val_bg,
        );
        let frac = ((anim_duration - 0.1) / 4.9).clamp(0.0, 1.0);
        let track_r = Rect::from_center_size(slider_r.center(), Vec2::new(slider_r.width(), 3.0));
        ui.painter().rect_filled(track_r, CornerRadius::same(1), Color32::from_rgb(0x3C, 0x3C, 0x42));
        let fill_w = (track_r.width() * frac).round();
        if fill_w > 0.0 {
            ui.painter().rect_filled(
                Rect::from_min_size(track_r.min, Vec2::new(fill_w, 3.0)),
                CornerRadius::same(1),
                rgb(EditorPalette::BRAND_CYAN),
            );
        }
        let knob_c = Pos2::new((track_r.min.x + fill_w).round(), track_r.center().y);
        if sl_resp.hovered() || sl_resp.dragged() {
            ui.painter().circle_filled(knob_c, 8.0, Color32::from_rgba_unmultiplied(0, 216, 224, 52));
        }
        ui.painter().circle_filled(knob_c, 5.2, Color32::WHITE);
    }
}

/// Returns the static catalog slice backing a `cat_key` (`1..=7`).
fn video_anim_catalog(cat_key: usize) -> &'static [AnimCardSpec] {
    match cat_key {
        2 => &ANIM_IN_BASIC_CARDS,
        3 => ANIM_OUT_CARDS,
        4 => ANIM_COMBO_CARDS,
        5 => ANIM_LIGHT_CARDS,
        6 => ANIM_GLITCH_CARDS,
        7 => ANIM_MASK_CARDS,
        _ => &ANIM_IN_TRENDING_CARDS,
    }
}

/// Resolves a single Video Animation card spec safely by catalog key and index.
fn resolve_video_anim_spec(cat_key: usize, card_idx: usize) -> Option<&'static AnimCardSpec> {
    video_anim_catalog(cat_key).get(card_idx)
}

/// Computes the ordered `(cat_key, card_idx)` list for the active Video Animation tab/category/query.
fn filter_video_anim_entries(
    active_sub: usize,
    active_cat: usize,
    favorites: &[(usize, usize)],
    query: &str,
) -> Vec<(usize, usize)> {
    let cat_key_opt = match active_cat {
        0 => None,
        3 => Some(5),
        4 => Some(6),
        5 => Some(7),
        1 if active_sub == 0 => Some(1),
        2 if active_sub == 0 => Some(2),
        1 | 2 if active_sub == 1 => Some(3),
        1 | 2 if active_sub == 2 => Some(4),
        _ => return Vec::new(),
    };
    let mut entries: Vec<(usize, usize)> = match cat_key_opt {
        None => favorites.to_vec(),
        Some(key) => (0..video_anim_catalog(key).len()).map(|i| (key, i)).collect(),
    };
    let needle = query.trim().to_ascii_lowercase();
    if !needle.is_empty() {
        entries.retain(|&(cat_key, card_idx)| {
            resolve_video_anim_spec(cat_key, card_idx)
                .is_some_and(|item| item.tone != 0 && item.label.to_ascii_lowercase().contains(&needle))
        });
    }
    entries
}

fn fit_video_anim_label(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    label: &str,
    font_size: f32,
    max_w: f32,
    fg: Color32,
    bg: Color32,
) -> String {
    if label.contains("...")
        || cleartype_text.measure_width(ui, label, font_size, CtWeight::Regular, fg, bg) <= max_w
    {
        return label.to_owned();
    }
    let chars: Vec<char> = label.chars().collect();
    if chars.len() <= 5 {
        return label.to_owned();
    }
    for cut in 1..chars.len() / 2 {
        let head: String = chars[..(chars.len() / 2 - cut).max(2)].iter().collect();
        let tail: String = chars[(chars.len() - (chars.len() / 2 - cut).max(2))..].iter().collect();
        let candidate = format!("{head}...{tail}");
        if cleartype_text.measure_width(ui, &candidate, font_size, CtWeight::Regular, fg, bg) <= max_w {
            return candidate;
        }
    }
    label.to_owned()
}

fn paint_anim_preview_tile(painter: &egui::Painter, rect: Rect, tone: u8, seed: usize) {
    let (bg, accent, glow) = match tone {
        1 => (Color32::from_rgb(0x36, 0x4A, 0x62), Color32::from_rgb(0x98, 0xB2, 0xCC), Color32::from_rgb(0xC2, 0x2A, 0x2A)),
        2 => (Color32::from_rgb(0x10, 0x12, 0x16), Color32::from_rgb(0x4E, 0x56, 0x64), Color32::from_rgb(0x7A, 0x86, 0x98)),
        3 => (Color32::from_rgb(0xE8, 0xEA, 0xEE), Color32::from_rgb(0x8E, 0x96, 0xA4), Color32::from_rgb(0x38, 0x42, 0x52)),
        4 => (Color32::from_rgb(0x4E, 0x36, 0x68), Color32::from_rgb(0x88, 0x72, 0xE6), Color32::from_rgb(0xC8, 0x96, 0xF8)),
        5 => (Color32::from_rgb(0x28, 0x1A, 0x14), Color32::from_rgb(0xE8, 0x8A, 0x2A), Color32::from_rgb(0xF8, 0xC8, 0x58)),
        6 => (Color32::from_rgb(0x18, 0x34, 0x48), Color32::from_rgb(0x48, 0x9A, 0xCC), Color32::from_rgb(0x88, 0xD8, 0xF4)),
        _ => (Color32::from_rgb(0x52, 0x16, 0x16), Color32::from_rgb(0xC8, 0x32, 0x2E), Color32::from_rgb(0xF2, 0xC4, 0x48)),
    };
    painter.rect_filled(
        rect,
        CornerRadius::same(TextAnimationPanelMetrics::CARD_CORNER_RADIUS),
        bg,
    );
    let cc = rect.center();
    let dx = ((seed % 5) as f32 - 2.0) * 2.0;
    let inner_frame = Rect::from_center_size(
        Pos2::new(cc.x + dx * 0.4, cc.y - 3.5),
        Vec2::new(rect.width() * 0.56, rect.height() * 0.44),
    );
    painter.rect_filled(
        inner_frame,
        CornerRadius::same(4),
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 64),
    );
    painter.rect_stroke(
        inner_frame,
        CornerRadius::same(4),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 120)),
        egui::StrokeKind::Inside,
    );
    match seed % 3 {
        0 => {
            painter.circle_filled(
                Pos2::new(cc.x + dx, cc.y - 4.0),
                rect.width() * 0.24,
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 110),
            );
            painter.circle_filled(
                Pos2::new(cc.x + dx * 0.5, cc.y - 2.5),
                rect.width() * 0.11,
                Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 175),
            );
        }
        1 => {
            painter.line_segment(
                [Pos2::new(rect.min.x + 8.0, rect.max.y - 16.0), Pos2::new(rect.max.x - 8.0, rect.min.y + 10.0)],
                Stroke::new(2.2, Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 150)),
            );
            painter.circle_filled(
                Pos2::new(cc.x + dx * 0.4, cc.y - 3.0),
                rect.width() * 0.14,
                Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 155),
            );
        }
        _ => {
            for k in -1..=1 {
                let y = cc.y - 3.0 + (k as f32) * 5.0;
                painter.line_segment(
                    [Pos2::new(rect.min.x + 10.0, y), Pos2::new(rect.max.x - 10.0, y)],
                    Stroke::new(1.3, Color32::from_rgba_unmultiplied(glow.r(), glow.g(), glow.b(), 140)),
                );
            }
        }
    }
    painter.rect_stroke(
        rect,
        CornerRadius::same(TextAnimationPanelMetrics::CARD_CORNER_RADIUS),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 16)),
        egui::StrokeKind::Inside,
    );
}

fn paint_download_badge(painter: &egui::Painter, center: Pos2) {
    painter.circle_filled(center, 6.5, Color32::from_rgba_unmultiplied(0x14, 0x14, 0x16, 175));
    let stroke = Stroke::new(1.15, Color32::from_rgb(0xE8, 0xE8, 0xEC));
    painter.line_segment([Pos2::new(center.x, center.y - 3.2), Pos2::new(center.x, center.y + 1.2)], stroke);
    painter.line_segment([Pos2::new(center.x - 2.1, center.y - 0.6), Pos2::new(center.x, center.y + 1.5)], stroke);
    painter.line_segment([Pos2::new(center.x + 2.1, center.y - 0.6), Pos2::new(center.x, center.y + 1.5)], stroke);
    painter.line_segment([Pos2::new(center.x - 2.6, center.y + 3.0), Pos2::new(center.x + 2.6, center.y + 3.0)], stroke);
}

/// Draws a crisp concave 5-point filled star using a triangle-fan `egui::Mesh`.
fn paint_filled_star(painter: &egui::Painter, center: Pos2, outer_r: f32, inner_r: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    for k in 0..10 {
        let ang = -std::f32::consts::FRAC_PI_2 + (k as f32) * std::f32::consts::PI / 5.0;
        let rad = if k % 2 == 0 { outer_r } else { inner_r };
        mesh.colored_vertex(Pos2::new(center.x + ang.cos() * rad, center.y + ang.sin() * rad), color);
    }
    for k in 0..10u32 {
        mesh.add_triangle(0, 1 + k, 1 + (k + 1) % 10);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_star_outline(painter: &egui::Painter, center: Pos2, outer_r: f32, inner_r: f32, color: Color32) {
    let mut pts = Vec::with_capacity(11);
    for k in 0..=10 {
        let idx = k % 10;
        let ang = -std::f32::consts::FRAC_PI_2 + (idx as f32) * std::f32::consts::PI / 5.0;
        let rad = if idx % 2 == 0 { outer_r } else { inner_r };
        pts.push(Pos2::new(center.x + ang.cos() * rad, center.y + ang.sin() * rad));
    }
    painter.add(egui::Shape::line(pts, Stroke::new(1.0, color)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_tab_sections_match_capcut_screenshots() {
        assert_eq!(ANIM_SUB_TABS, ["In", "Out", "Combo"]);
        assert_eq!(ANIM_CAT_PILLS, ["Trending", "Basic", "Light", "Glitch", "Mask"]);
        assert_eq!(ANIM_IN_TRENDING_CARDS.len(), 162);
        assert_eq!(ANIM_IN_TRENDING_CARDS[0].label, "None");
        assert_eq!(ANIM_IN_TRENDING_CARDS[1].label, "Sticky Note");
        assert_eq!(ANIM_IN_TRENDING_CARDS[5].label, "Fade In");
        assert!(!ANIM_IN_TRENDING_CARDS[5].pro && !ANIM_IN_TRENDING_CARDS[5].download);
        assert_eq!(ANIM_IN_TRENDING_CARDS[161].label, "Venom...lat 2");
        assert!(ANIM_IN_TRENDING_CARDS[161].pro && ANIM_IN_TRENDING_CARDS[161].download);
        assert_eq!(ANIM_IN_BASIC_CARDS.len(), 179);
        assert_eq!(ANIM_IN_BASIC_CARDS[0].label, "None");
        assert_eq!(ANIM_IN_BASIC_CARDS[1].label, "Blurry Push");
        assert_eq!(ANIM_IN_BASIC_CARDS[5].label, "Fade In");
        assert!(!ANIM_IN_BASIC_CARDS[5].pro && !ANIM_IN_BASIC_CARDS[5].download);
        assert_eq!(ANIM_IN_BASIC_CARDS[178].label, "Spin Blur");
        assert!(ANIM_IN_BASIC_CARDS[178].pro && ANIM_IN_BASIC_CARDS[178].download);
    }

    #[test]
    fn video_animation_out_combo_categories_and_search_filter_work() {
        assert_eq!(ANIM_OUT_CARDS.len(), 20);
        assert_eq!(ANIM_OUT_CARDS[1].label, "Fade Out");
        assert_eq!(ANIM_COMBO_CARDS.len(), 20);
        assert_eq!(ANIM_COMBO_CARDS[1].label, "Pendulum 1");
        assert_eq!(ANIM_LIGHT_CARDS.len(), 12);
        assert_eq!(ANIM_GLITCH_CARDS.len(), 12);
        assert_eq!(ANIM_MASK_CARDS.len(), 12);

        // Out + Trending & Combo + Basic resolve cleanly.
        assert_eq!(filter_video_anim_entries(1, 1, &[], "").len(), 20);
        assert_eq!(filter_video_anim_entries(2, 2, &[], "").len(), 20);
        // Light/Glitch/Mask categories work regardless of sub-tab.
        assert_eq!(filter_video_anim_entries(0, 3, &[], "").len(), 12);
        assert_eq!(filter_video_anim_entries(1, 4, &[], "").len(), 12);
        assert_eq!(filter_video_anim_entries(2, 5, &[], "").len(), 12);

        // Case-insensitive search excludes `None` and finds matching cards.
        let fade_hits = filter_video_anim_entries(0, 1, &[], "FADE");
        assert!(!fade_hits.is_empty());
        for (cat_key, idx) in fade_hits {
            let spec = resolve_video_anim_spec(cat_key, idx).expect("spec");
            assert_ne!(spec.tone, 0);
            assert!(spec.label.to_ascii_lowercase().contains("fade"));
        }

        // Favorites category respects star list and search filter.
        let favs = vec![(1, 5), (3, 1)];
        assert_eq!(filter_video_anim_entries(0, 0, &favs, "").len(), 2);
        assert_eq!(filter_video_anim_entries(0, 0, &favs, "out").len(), 1);
    }

    #[test]
    fn video_animation_tab_renders_duration_slider_when_non_none_selected() {
        let ctx = egui::Context::default();
        let icons = EditorIconTextures::load(&ctx);
        let mut ct = ClearTypeTextCache::default();
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::NULL.with("ed_anim_cat_idx"), 1usize);
            d.insert_temp(egui::Id::NULL.with("ed_anim_selected_idx"), (1usize, 5usize));
            d.insert_temp(egui::Id::NULL.with("ed_anim_duration_secs"), 1.2f32);
        });
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let body = Rect::from_min_size(Pos2::new(900.0, 48.0), Vec2::new(340.0, 540.0));
        let slider_pos = Pos2::new(body.max.x - 62.0, body.max.y - 16.0);
        let mut dur_bar_meshes = 0usize;
        for (dt, events) in [
            (0.1, Vec::new()),
            (
                0.2,
                vec![
                    egui::Event::PointerMoved(slider_pos),
                    egui::Event::PointerButton {
                        pos: slider_pos,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            ),
            (
                0.25,
                vec![egui::Event::PointerButton {
                    pos: slider_pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            ),
        ] {
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(screen),
                    time: Some(dt),
                    events,
                    ..Default::default()
                },
                |ui| {
                    render_animation_inspector_tab(
                        ui,
                        body,
                        Color32::from_rgb(0x21, 0x22, 0x26),
                        &icons,
                        &mut ct,
                        uv,
                    );
                },
            );
            for clipped in &out.shapes {
                if let egui::epaint::Shape::Mesh(m) = &clipped.shape
                    && m.vertices.iter().any(|v| v.pos.y >= body.max.y - 34.0)
                {
                    dur_bar_meshes += 1;
                }
            }
            out.textures_delta.clear();
        }
        assert!(dur_bar_meshes >= 2, "expected Duration label + pill ClearType meshes, got {dur_bar_meshes}");
        let dur = ctx
            .data(|d| d.get_temp::<f32>(egui::Id::NULL.with("ed_anim_duration_secs")))
            .expect("updated duration");
        assert!(dur > 2.5 && dur <= 5.0, "expected click on right side of slider to raise duration, got {dur}");
        assert!(((dur * 10.0).round() - dur * 10.0).abs() < 0.001, "expected 0.1s snap, got {dur}");
    }
}
