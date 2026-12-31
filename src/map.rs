//! Dungeon map: tiles, procedural generation, collision.
//!
//! The map is measured in tiles; each tile renders as TILE_PX x TILE_PX
//! pixels (see sprites.rs). The map is larger than the screen — the
//! renderer follows the player with a camera.

use rand::Rng;

pub const MAP_WIDTH: usize = 40;
pub const MAP_HEIGHT: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Wall,
    Floor,
}

impl Tile {
    pub fn is_walkable(self) -> bool {
        matches!(self, Tile::Floor)
    }
}

#[derive(Clone)]
pub struct Map {
    pub tiles: Vec<Vec<Tile>>,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Rect {
    pub fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self { x, y, width, height }
    }

    pub fn center(&self) -> (usize, usize) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x <= other.x + other.width
            && self.x + self.width >= other.x
            && self.y <= other.y + other.height
            && self.y + self.height >= other.y
    }
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            tiles: vec![vec![Tile::Wall; width]; height],
            width,
            height,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Tile {
        if x < self.width && y < self.height {
            self.tiles[y][x]
        } else {
            Tile::Wall
        }
    }

    pub fn set(&mut self, x: usize, y: usize, tile: Tile) {
        if x < self.width && y < self.height {
            self.tiles[y][x] = tile;
        }
    }

    pub fn is_walkable(&self, x: f64, y: f64) -> bool {
        if x < 0.0 || y < 0.0 {
            return false;
        }
        let tx = x as usize;
        let ty = y as usize;
        self.get(tx, ty).is_walkable()
    }

    /// Generate a dungeon with rooms connected by corridors.
    /// Retries until a reasonably sized dungeon comes out.
    pub fn generate() -> (Self, Vec<(usize, usize)>) {
        let mut best: Option<(Self, Vec<(usize, usize)>)> = None;
        for _ in 0..8 {
            let (map, rooms) = Self::generate_once();
            if rooms.len() >= 6 {
                return (map, rooms);
            }
            if best.as_ref().map_or(true, |(_, r)| rooms.len() > r.len()) {
                best = Some((map, rooms));
            }
        }
        best.unwrap()
    }

    fn generate_once() -> (Self, Vec<(usize, usize)>) {
        let mut map = Map::new(MAP_WIDTH, MAP_HEIGHT);
        let mut rng = rand::thread_rng();
        let mut rooms: Vec<Rect> = Vec::new();
        let mut room_centers: Vec<(usize, usize)> = Vec::new();

        const MAX_ROOMS: usize = 10;
        const ROOM_MIN_SIZE: usize = 3;
        const ROOM_MAX_SIZE: usize = 7;

        for _ in 0..MAX_ROOMS {
            let w = rng.gen_range(ROOM_MIN_SIZE..=ROOM_MAX_SIZE);
            let h = rng.gen_range(ROOM_MIN_SIZE..=ROOM_MAX_SIZE);
            let x = rng.gen_range(1..MAP_WIDTH - w - 1);
            let y = rng.gen_range(1..MAP_HEIGHT - h - 1);
            let new_room = Rect::new(x, y, w, h);

            if rooms.iter().any(|r| r.intersects(&new_room)) {
                continue;
            }

            map.carve_room(&new_room);

            if let Some(prev_center) = room_centers.last() {
                let (cx, cy) = new_room.center();
                map.carve_corridor(*prev_center, (cx, cy));
            }

            room_centers.push(new_room.center());
            rooms.push(new_room);
        }

        (map, room_centers)
    }

    fn carve_room(&mut self, room: &Rect) {
        for y in room.y..room.y + room.height {
            for x in room.x..room.x + room.width {
                self.set(x, y, Tile::Floor);
            }
        }
    }

    fn carve_corridor(&mut self, from: (usize, usize), to: (usize, usize)) {
        let (mut x, mut y) = from;
        let (tx, ty) = to;

        while x != tx {
            self.set(x, y, Tile::Floor);
            if x < tx {
                x += 1;
            } else {
                x -= 1;
            }
        }
        while y != ty {
            self.set(x, y, Tile::Floor);
            if y < ty {
                y += 1;
            } else {
                y -= 1;
            }
        }
        self.set(tx, ty, Tile::Floor);
    }
}
