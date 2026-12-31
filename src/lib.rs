//! Ayo Mondok! Simulator santri baru. Rust murni -> WebAssembly.
//! Browser hanya menggambar (WebGL2), membunyikan suara, dan menampilkan tombol.
mod math; mod mesh; mod people; mod story; mod world; mod attaqwa; mod game;
use game::*;
use std::ptr::addr_of_mut;

#[link(wasm_import_module = "env")]
extern "C" { fn ui(p: *const u8, n: usize); fn sfx(id: u32); }
static mut G: Option<Game> = None;
static mut SHAPES: Vec<mesh::Mesh> = Vec::new();
#[allow(static_mut_refs)]
fn g() -> &'static mut Game { unsafe { (*addr_of_mut!(G)).as_mut().unwrap() } }
fn shapes() -> &'static mut Vec<mesh::Mesh> { unsafe { &mut *addr_of_mut!(SHAPES) } }
fn send(s: &str) { unsafe { ui(s.as_ptr(), s.len()) } }
fn flush() { let u = std::mem::take(&mut g().ui); for s in &u { send(s) } let f = std::mem::take(&mut g().sfx); for i in f { unsafe { sfx(i) } } }

#[no_mangle] pub extern "C" fn init() {
    std::panic::set_hook(Box::new(|i| send(&format!("panic|{i}"))));
    unsafe { *addr_of_mut!(G) = Some(Game::new()) } *shapes() = mesh::shapes();
    for s in &g().w.signs { send(&format!("sign|{s}")) }
    for (r, k) in &g().w.map { send(&format!("map|{}|{}|{}|{}|{}", r[0], r[1], r[2], r[3], k)) }
    for p in PLACES { send(&format!("place|{}", p.0)) }
}
#[no_mangle] pub extern "C" fn v_ptr(s: i32) -> *const u8 { let m = if s < 0 { &g().w.m } else { &shapes()[s as usize] }; m.v.as_ptr() as *const u8 }
#[no_mangle] pub extern "C" fn v_len(s: i32) -> usize { let m = if s < 0 { &g().w.m } else { &shapes()[s as usize] }; m.v.len() * std::mem::size_of::<mesh::Vtx>() }
#[no_mangle] pub extern "C" fn i_ptr(s: i32) -> *const u32 { let m = if s < 0 { &g().w.m } else { &shapes()[s as usize] }; m.i.as_ptr() }
#[no_mangle] pub extern "C" fn i_len(s: i32) -> usize { let m = if s < 0 { &g().w.m } else { &shapes()[s as usize] }; m.i.len() }
#[no_mangle] pub extern "C" fn n_ptr(s: usize) -> *const f32 { g().inst.d[s].as_ptr() }
#[no_mangle] pub extern "C" fn n_len(s: usize) -> usize { g().inst.d[s].len() }
#[no_mangle] pub extern "C" fn u_ptr() -> *const f32 { g().u.as_ptr() }
#[no_mangle] pub extern "C" fn ao(i: usize, k: usize) -> f32 { g().w.ao.get(i).map_or(0., |a| a[k]) }
#[no_mangle] pub extern "C" fn input(mx: f32, mz: f32, lx: f32, ly: f32, held: i32, edge: i32, rel: i32) { let i = &mut g().inp; i.mx = mx; i.mz = mz; i.lx = lx; i.ly = ly; i.held = held != 0; i.edge = edge != 0; i.rel = rel != 0; }
#[no_mangle] pub extern "C" fn frame(dt: f32, asp: f32) { g().aspect(asp); g().frame(dt); flush() }
#[no_mangle] pub extern "C" fn start(free: i32, m: usize) { g().start(free != 0, m); flush() }
#[no_mangle] pub extern "C" fn choice(i: usize) { g().choice(i); flush() }
#[no_mangle] pub extern "C" fn teleport(i: usize) { g().teleport(i); flush() }
#[no_mangle] pub extern "C" fn set_hour(h: f32) { g().set_hour(h) }
#[no_mangle] pub extern "C" fn resume_free() { g().resume_free(); flush() }
#[no_mangle] pub extern "C" fn debug(x: f32, z: f32, yaw: f32, pitch: f32, hour: f32) { g().debug(x, z, yaw, pitch, hour) }
#[no_mangle] pub extern "C" fn set_star(i: usize, n: u8) { g().set_star(i, n) }
