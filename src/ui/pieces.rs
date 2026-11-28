use std::collections::HashMap;
use std::sync::Arc;

use rune::image::{Image, ImageCache};
use rune::Waker;
use shakmaty::Role;

use crate::domain::game::Color;

#[derive(Clone, Copy, Debug)]
pub struct PieceSetMeta {
    pub id: &'static str,
    pub label: &'static str,
    pub author: &'static str,
    pub license: &'static str,
}

pub const PIECE_SETS: &[PieceSetMeta] = &[
    PieceSetMeta {
        id: "cburnett",
        label: "Cburnett",
        author: "Colin M.L. Burnett",
        license: "GPLv2+",
    },
    PieceSetMeta {
        id: "merida",
        label: "Merida",
        author: "Armando Hernandez Marroquin",
        license: "GPLv2+",
    },
    PieceSetMeta {
        id: "chessnut",
        label: "Chessnut",
        author: "Alexis Luengas",
        license: "Apache 2.0",
    },
    PieceSetMeta {
        id: "rhosgfx",
        label: "Rhosgfx",
        author: "RhosGFX",
        license: "CC0 1.0",
    },
    PieceSetMeta {
        id: "celtic",
        label: "Celtic",
        author: "Maurizio Monge",
        license: "MIT",
    },
    PieceSetMeta {
        id: "kiwen-suwi",
        label: "Kiwen Suwi",
        author: "neverRare",
        license: "CC BY 4.0",
    },
];

pub fn piece_set_meta(id: &str) -> PieceSetMeta {
    PIECE_SETS
        .iter()
        .copied()
        .find(|s| s.id == id)
        .unwrap_or(PIECE_SETS[0])
}

macro_rules! piece_set_bytes {
    ($dir:literal) => {
        [
            include_bytes!(concat!("../../assets/pieces/", $dir, "/wP.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/wN.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/wB.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/wR.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/wQ.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/wK.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/bP.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/bN.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/bB.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/bR.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/bQ.svg")).as_slice(),
            include_bytes!(concat!("../../assets/pieces/", $dir, "/bK.svg")).as_slice(),
        ]
    };
}

const CBURNETT: [&[u8]; 12] = piece_set_bytes!("cburnett");
const MERIDA: [&[u8]; 12] = piece_set_bytes!("merida");
const CHESSNUT: [&[u8]; 12] = piece_set_bytes!("chessnut");
const RHOSGFX: [&[u8]; 12] = piece_set_bytes!("rhosgfx");
const CELTIC: [&[u8]; 12] = piece_set_bytes!("celtic");
const KIWEN_SUWI: [&[u8]; 12] = piece_set_bytes!("kiwen-suwi");

fn piece_index(color: Color, role: Role) -> usize {
    let base = match color {
        Color::White => 0,
        Color::Black => 6,
    };
    let offset = match role {
        Role::Pawn => 0,
        Role::Knight => 1,
        Role::Bishop => 2,
        Role::Rook => 3,
        Role::Queen => 4,
        Role::King => 5,
    };
    base + offset
}

pub fn piece_svg_bytes(set: &str, color: Color, role: Role) -> &'static [u8] {
    let arr = match set {
        "merida" => &MERIDA,
        "chessnut" => &CHESSNUT,
        "rhosgfx" => &RHOSGFX,
        "celtic" => &CELTIC,
        "kiwen-suwi" => &KIWEN_SUWI,
        _ => &CBURNETT,
    };
    arr[piece_index(color, role)]
}

#[derive(Clone)]
pub struct PieceAtlas {
    cache: Arc<ImageCache>,
    images: HashMap<(&'static str, usize), Image>,
}

impl PieceAtlas {
    pub fn new(waker: Waker) -> Self {
        let cache = Arc::new(ImageCache::new(waker));
        let mut atlas = Self {
            cache,
            images: HashMap::new(),
        };
        atlas.preload_all();
        atlas
    }

    pub fn dummy() -> Self {
        Self::new(Arc::new(|| {}))
    }

    fn preload_all(&mut self) {
        for meta in PIECE_SETS {
            for idx in 0..12 {
                let bytes = match meta.id {
                    "merida" => MERIDA[idx],
                    "chessnut" => CHESSNUT[idx],
                    "rhosgfx" => RHOSGFX[idx],
                    "celtic" => CELTIC[idx],
                    "kiwen-suwi" => KIWEN_SUWI[idx],
                    _ => CBURNETT[idx],
                };
                // Rasterize at 72 pt @ 2x (144 px) so both full board and thumbnails stay razor-sharp.
                let img = self.cache.svg(bytes, 72.0, 2.0);
                self.images.insert((meta.id, idx), img);
            }
        }
    }

    pub fn get(&self, set: &str, color: Color, role: Role) -> Option<&Image> {
        let idx = piece_index(color, role);
        let key = piece_set_meta(set).id;
        self.images.get(&(key, idx))
    }

    pub fn wait_set(&self, set: &str) {
        let key = piece_set_meta(set).id;
        for idx in 0..12 {
            if let Some(img) = self.images.get(&(key, idx)) {
                let _ = img.wait();
            }
        }
    }
}
