mod cpu;
mod opscodes;
mod ppu;
mod bus;
mod cartridge;
mod apu;

use cartridge::Cartridge;
use bus::Bus;
use cpu::CPU;
use ppu::PPU;

use sdl3::pixels::{Color, PixelFormat};
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::Keycode;
use sdl3::rect::Rect;

fn main() {

  let sdl_context = sdl3::init().unwrap();
  let video_subsystem = sdl_context.video().unwrap();
  let window = video_subsystem.window("SNES Emulator", 512, 448)
        .position_centered()
        .build()
        .unwrap();

  let mut canvas = window.into_canvas();

  let creator = canvas.texture_creator();
  let mut texture = creator
    .create_texture_target(PixelFormat::RGB24, 512, 448)
    .unwrap();

  canvas.set_draw_color(Color::RGB(0, 0, 0));
  canvas.clear();
  canvas.present();

  let mut event_pump = sdl_context.event_pump().unwrap();

  // // TODO BGは1024個のタイルがあるので、、32*32
  let window2 = video_subsystem.window("BG DEBUG", 32 * 8, 32 * 8)
        .position_centered()
        .build()
        .unwrap();
  let mut canvas2 = window2.into_canvas();

  let creator2 = canvas2.texture_creator();
  let mut texture2 = creator2
    .create_texture_target(PixelFormat::RGB24, 32 * 8, 32 * 8)
    .unwrap();
  canvas2.set_draw_color(Color::RGB(0, 0, 0));
  canvas2.clear();
  canvas2.present();

  let cartridge = Cartridge::new("rom/SNES/TEST/cputest-full.sfc");
  //let cartridge = Cartridge::new("rom/SNES/TEST/gradient-test.sfc");
  // let cartridge = Cartridge::new("rom/SNES/TEST/ppubusact.sfc");
  let cartridge = Cartridge::new("rom/SNES/ROM/CHRONO TRIGGER/50/Chrono Trigger (Japan).sfc");
  // let cartridge = Cartridge::new("rom/SNES/ROM/SUPERMARIO COLLECTION/61/Super Mario Collection (Japan).sfc");
  // let cartridge = Cartridge::new("rom/SNES/ROM/SUPER BOMBERMAN/77/Super Bomberman (Japan).sfc");
  // let cartridge = Cartridge::new("rom/SNES/ROM/DRAGONQUEST5/56/Dragon Quest V - Tenkuu no Hanayome (Japan).sfc");
  // let cartridge= Cartridge::new("rom/SNES/ROM/FINAL FANTASY 4/80/Final Fantasy IV (Japan) (Rev 1).sfc");
  let ppu = PPU::new();
  let bus = Bus::new(
    ppu,
    cartridge,
  );
  let mut cpu = CPU::new(bus);

  cpu.reset();
  let mut frame = 0;

  'running: loop {
    cpu.run();
    if cpu.bus.ppu.frame_updated {
      cpu.bus.ppu.frame_updated = false;
      frame += 1;

      for event in event_pump.poll_iter() {
        match event {
          Event::Quit {..} | Event::Window {
            win_event: WindowEvent::CloseRequested,
            ..
          } |
          Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
              break 'running
          },

          // JOY1
          // L => a	x	l	r 0 0 0 0
          // H => b	y	e	t	U	D	L	R
          // A
          Event::KeyDown { keycode: Some(Keycode::A), .. } => {
            cpu.bus.joy1l = cpu.bus.joy1l | 0x80;
          }
          Event::KeyUp { keycode: Some(Keycode::A), .. } => {
            cpu.bus.joy1l = cpu.bus.joy1l & (!0x80);
          }
          // B
          Event::KeyDown { keycode: Some(Keycode::S), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x80;
          }
          Event::KeyUp { keycode: Some(Keycode::S), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x80);
          }
          // Up
          Event::KeyDown { keycode: Some(Keycode::Up), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x08;
          }
          Event::KeyUp { keycode: Some(Keycode::Up), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x08);
          }
          // Down
          Event::KeyDown { keycode: Some(Keycode::Down), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x04;
          }
          Event::KeyUp { keycode: Some(Keycode::Down), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x04);
          }
          // Left
          Event::KeyDown { keycode: Some(Keycode::Left), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x02;
          }
          Event::KeyUp { keycode: Some(Keycode::Left), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x02);
          }
          // Right
          Event::KeyDown { keycode: Some(Keycode::Right), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x01;
          }
          Event::KeyUp { keycode: Some(Keycode::Right), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x01);
          }
          // Start
          Event::KeyDown { keycode: Some(Keycode::Return), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x01;
          }
          Event::KeyUp { keycode: Some(Keycode::Return), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x10);
          }
          // Select
          Event::KeyDown { keycode: Some(Keycode::Space), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h | 0x20;
          }
          Event::KeyUp { keycode: Some(Keycode::Space), .. } => {
            cpu.bus.joy1h = cpu.bus.joy1h & (!0x20);
          }
          _ => {}
        }
      }

      canvas.clear();
      // FIXME 高解像度モードの場合、screen_stateに合わせて256を変える。
      texture.update(None, &cpu.bus.ppu.screen_state, 256 * 3).unwrap();
      // FIXME 一旦2倍。
      canvas.copy(&texture, Rect::new(0, 0, 255, 255), Rect::new(0, 0, 512, 512)).unwrap();

      canvas.set_draw_color((255, 0, 0));
      canvas.draw_debug_text(format!("FRAME: {}", frame).as_str(), (0, 100)).unwrap();

      canvas.present();

      canvas2.clear();
      texture2.update(None, &cpu.bus.ppu.debug_screen_state, 32 * 8 * 3).unwrap();
      canvas2.copy(&texture2, None, None).unwrap();
      canvas2.present();
    }

    // ::std::thread::sleep(Duration::new(0,   1_000_000_000u32 / 60));
  }
}
