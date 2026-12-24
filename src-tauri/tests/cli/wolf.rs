//! `open` on a packed Wolf RPG game, and `open --unpack`.
//!
//! The game is the synthetic Wolf 2.x one of `tests/e2e_project_flow.rs`,
//! packed with `unwolf` as in `engines/wolf/unpack.rs`.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::world::World;

const MESSAGE: &str = "こんにちは、旅の人";

/// Database magic of a Shift-JIS (Wolf 2.x) game, as `dat_parser::DB_MAGIC_SJIS`.
const WOLF_DB_MAGIC_SJIS: [u8; 9] = [0x57, 0x00, 0x00, 0x4F, 0x4C, 0x00, 0x46, 0x4D, 0x00];

/// The `Data/BasicData/` of a Wolf 2.x game decrypted by UberWolf (plan UW):
/// `SysDatabase.dat` declares the Shift-JIS encoding (UW-D4) and a `.project`
/// makes the folder recognisable (UW-D3). Neither pairs with the other, so no
/// database is extracted.
fn write_wolf_v2_basic_data(game_root: &Path) {
    let basic_data = game_root.join("Data").join("BasicData");
    std::fs::create_dir_all(&basic_data).unwrap();
    let mut sys_database = vec![0x00]; // indicator = unencrypted
    sys_database.extend_from_slice(&WOLF_DB_MAGIC_SJIS);
    sys_database.push(0xC1);
    std::fs::write(basic_data.join("SysDatabase.dat"), sys_database).unwrap();
    std::fs::write(basic_data.join("DataBase.project"), b"").unwrap();
}

/// Length-prefixed Wolf string (byte count includes the trailing NUL).
fn wolf_string(bytes: &[u8]) -> Vec<u8> {
    let mut out = ((bytes.len() + 1) as u32).to_le_bytes().to_vec();
    out.extend_from_slice(bytes);
    out.push(0);
    out
}

/// A Wolf 2.x map stored in clear (version `0x64`, Shift-JIS): one event, one
/// page, one Show Message (`101`) command carrying `message`.
fn wolf_v2_map(message: &str) -> Vec<u8> {
    let (sjis, _, had_errors) = encoding_rs::SHIFT_JIS.encode(message);
    assert!(!had_errors, "test message must be Shift-JIS");
    let mut b = Vec::new();
    b.extend_from_slice(&[0u8; 10]);
    b.extend_from_slice(b"WOLFM");
    b.extend_from_slice(&[0u8; 5]); // NUL, Shift-JIS flag (byte 16), padding
    b.extend_from_slice(&0x64u32.to_le_bytes()); // version: stored in clear
    b.push(0); // unknown2
    b.extend(wolf_string(b"map"));
    for v in [1u32, 1, 1, 1] {
        b.extend_from_slice(&v.to_le_bytes()); // tileset, width, height, events
    }
    b.extend_from_slice(&[0u8; 12]); // 1x1 tiles, 3 layers
    b.push(0x6F); // event
    b.extend_from_slice(&[0x39, 0x30, 0x00, 0x00]);
    b.extend_from_slice(&0u32.to_le_bytes()); // id
    b.extend(wolf_string(b"EV001"));
    b.extend_from_slice(&0u32.to_le_bytes()); // x
    b.extend_from_slice(&0u32.to_le_bytes()); // y
    b.extend_from_slice(&1u32.to_le_bytes()); // page count
    b.extend_from_slice(&[0u8; 4]); // event magic 2
    b.push(0x79); // page
    b.extend_from_slice(&0u32.to_le_bytes()); // unknown1
    b.extend(wolf_string(b"")); // graphic name
    b.extend_from_slice(&[0u8; 4]); // direction, frame, opacity, render mode
    b.extend_from_slice(&[0u8; 37]); // conditions
    b.extend_from_slice(&[0u8; 4]); // movement
    b.extend_from_slice(&[0, 0]); // flags, route flags
    b.extend_from_slice(&0u32.to_le_bytes()); // route count
    b.extend_from_slice(&1u32.to_le_bytes()); // command count
    b.push(1); // args count + 1
    b.extend_from_slice(&101u32.to_le_bytes()); // Show Message
    b.push(0); // indent
    b.push(1); // string count
    b.extend(wolf_string(&sjis));
    b.push(0); // command terminator
    b.extend_from_slice(&0u32.to_le_bytes()); // features
    b.extend_from_slice(&[0, 0, 0]); // shadow, collision width / height
    b.push(0x7A); // end of page
    b.push(0x70); // end of event
    b.push(0x66); // end of map
    b
}

/// A game whose text archives are `Data/BasicData.wolf` and `Data/MapData.wolf`.
pub fn packed_game(world: &World, message: &str) -> PathBuf {
    let game = world.path().join("wolf");
    write_wolf_v2_basic_data(&game);
    let maps = game.join("Data").join("MapData");
    std::fs::create_dir_all(&maps).unwrap();
    std::fs::write(maps.join("Map001.mps"), wolf_v2_map(message)).unwrap();
    std::fs::write(game.join("Game.exe"), b"mock").unwrap();
    std::fs::write(game.join("Game.ini"), b"").unwrap();
    let mode = &unwolf::modes::default_modes()[3];
    for folder in ["BasicData", "MapData"] {
        let folder = game.join("Data").join(folder);
        unwolf::dxa::pack_directory(&folder, &folder.with_extension("wolf"), mode).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }
    game
}

#[test]
fn a_packed_wolf_game_is_only_unpacked_on_request() {
    let world = World::new();
    let game = packed_game(&world, MESSAGE);
    let path = game.to_str().unwrap();

    let refused = world.run_json(&["open", path]);
    assert_eq!(refused.code, 1, "{refused:#?}");
    assert_eq!(refused.error_code(), "wolf_packed");
    assert!(refused.stdout.contains("--unpack"));
    assert!(game.join("Data/MapData.wolf").is_file(), "nothing is moved");

    // A wrong option is seen before the archives are touched.
    let wrong = world.run_json(&["open", path, "--unpack", "--to", "x"]);
    assert_eq!(wrong.error_code(), "invalid_language");
    assert!(game.join("Data/MapData.wolf").is_file(), "nothing is moved");

    let opened = world.data(&["open", path, "--unpack"]);
    assert_eq!(opened["project"]["engine"], "wolf");
    assert_eq!(opened["stats"]["totalSegments"], 1);
    assert_eq!(opened["unpacked"]["moved"].as_array().unwrap().len(), 2);
    assert!(game.join("Hoshi2Star-archives/Data/MapData.wolf").is_file());

    // The option is harmless on a game already unpacked.
    let again = world.data(&["open", path, "--unpack"]);
    assert_eq!(again["wasRestored"], json!(true));
}

#[test]
fn one_decryption_at_a_time() {
    let world = World::new();
    let game = packed_game(&world, MESSAGE);
    let _held =
        hoshi2star_lib::core::project_lock::WolfUnpackLock::try_acquire(&world.data_dir()).unwrap();
    let run = world.run_json(&["open", game.to_str().unwrap(), "--unpack"]);
    assert_eq!(run.code, 6, "{run:#?}");
    assert_eq!(run.error_code(), "wolf_unpack_busy");
}
