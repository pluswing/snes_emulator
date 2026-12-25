use std::fs::{self, File};
use std::io::Read;
use std::io::Write;
use std::path::PathBuf;

pub struct Cartridge {
  rom: Vec<u8>,
  sram: Vec<u8>,
}

impl Cartridge {
  pub fn new(filename: &str) -> Self {
    let mut f = File::open(&filename).expect("no file found");
    let metadata = fs::metadata(&filename).expect("unable to read metadata");
    let mut rom = vec![0; metadata.len() as usize];
    f.read(&mut rom).expect("buffer overflow");

    // title
    // println!("{:02X?}", &rom[0xFFC0..=0xFFD4]);
    println!("MAPPING MODE: {:02X}, CHIPSET: {:02X}, ROM: 1<<{}KB, RAM: 1<<{}KB", rom[0xFFD5], rom[0xFFD6], rom[0xFFD7], rom[0xFFD8]);
    if rom[0xFFDA] == 0x33 {
      // 後期型拡張ヘッダあり
      println!("後期型拡張ヘッダ: {:02X?}", &rom[0xFFB0..=0xFFBF]);
    }
    // FIXME なおす！
    let sram_size = 1 << rom[0xFFD8] as usize;
    // MM: 0x31 = 0b0011_0001
    // CS: 0x02 = ROM+RAM+Battery
    Self {
      rom,
      sram: vec![0xFF; sram_size],
    }
  }

  fn mapping_mode(&self) -> u8 {
    let m = self.rom[0xFFD5] & 0x0F;
    if m == 0x0F {
      0
    } else {
      m
    }
  }

  fn read_rom(&self, bank: u8, addr: u16) -> u8 {
    match self.mapping_mode() {
      0x00 => {
        // lorom
        let addr = ((bank as u32 & 0x7F) << 15) | ((addr as u32) & 0x7FFF);
        self.rom[addr as usize]
      }
      0x01 => {
        // hirom
        let addr = ((bank as u32 & 0x3F) << 16) | (addr as u32);
        self.rom[addr as usize]
      }
      _ => panic!("read_rom should not supported mapping mode. MODE={}", self.mapping_mode())
    }
  }

  fn write_sram(&mut self, bank: u8, addr: u16, data: u8) {
    let addr = self.sram_addr(bank, addr);
    self.sram[addr] = data
  }

  fn read_sram(&self, bank: u8, addr: u16) -> u8 {
    let addr = self.sram_addr(bank, addr);
    self.sram[addr]
  }

  fn sram_addr(&self, bank: u8, addr: u16) -> usize {
    match self.mapping_mode() {
      0x00 => {
        // lorom
        addr as usize & 0x1FFF
      }
      0x01 => {
        // hirom
        let addr = addr as usize & 0x1FFF;
        let bank = bank as usize & 0x1F;
        addr * (0x2000 * bank)
      }
      _ => panic!("sram_addr should not supported mapping mode. MODE={}", self.mapping_mode())
    }
  }

  pub fn write(&mut self, bank: u8, addr: u16, data: u8) {
    match self.mapping_mode() {
      0x0 => {
        // LoROM/32K Banks             Mode 20 (LoROM)
        match bank {
          0x00..=0x2F => {
            // panic!("write ROM: {:02X}:{:04X}", bank, addr)
            println!("write ROM: {:02X}:{:04X}", bank, addr)
          }
          0x70..=0x7D => {
            match addr {
              0x0000..=0x7FFF => self.write_sram(bank, addr, data),
              0x8000..=0xFFFF => {
                panic!("should not write ROM: {:02X}:{:04X}", bank, addr)
              }
            }
          }
          0xF0..=0xFD => { // バンク$70 - $7Dのミラー
            match addr {
              0x0000..=0x7FFF => self.write_sram(bank, addr, data),
              0x8000..=0xFFFF => {
                panic!("should not write ROM: {:02X}:{:04X}", bank, addr)
              }
            }
          }
          0xFE..=0xFF => {
            match addr {
              0x0000..=0x7FFF => self.write_sram(bank, addr, data),
              0x8000..=0xFFFF => {
                panic!("should not write ROM: {:02X}:{:04X}", bank, addr)
              }
            }
          }
          _ => panic!("should not write ROM: {:02X}:{:04X}", bank, addr)
        }
      }
      0x1 => {
        // HiROM/64K Banks             Mode 21 (HiROM)
        match bank {
          0x00..=0x1F => {
            panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
          }
          0x20..=0x3F => {
            match addr {
              // 0x0000-0x1FFF	下位RAM => bus.rsで実装
              0x6000..=0x7FFF => self.write_sram(bank, addr, data),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0x40..=0x7D => {
            panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
          }
          // 0x7E => {}
          // 0x7F => {}
          //  -> bus.rsで実装。
          0x80..=0x9F => {
            // Mirror of $00–$1F
            panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
          }
          0xA0..=0xBF=> {
            // Mirror of $20–$3F
            match addr {
              // 0x0000-0x1FFF	下位RAM => bus.rsで実装
              0x6000..=0x7FFF => self.write_sram(bank, addr, data),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0xC0..=0xFD => {
            panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
          }
          0xFE..=0xFF => {
            panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
          }
          _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
        }
      }
      // 2=LoROM/32K Banks + S-DD1     Mode 22 (mappable) "Super MMC"
      // 3=LoROM/32K Banks + SA-1      Mode 23 (mappable) "Emulates Super MMC"
      // 5=HiROM/64K Banks             Mode 25 (ExHiROM)
      // A=HiROM/64K Banks + SPC7110   Mode 25? (mappable)
      mode => panic!("invalid mapping mode {:02X}", mode)
    }
  }

  pub fn read(&self, bank: u8, addr: u16) -> u8 {
    match self.mapping_mode() {
      0x0 => {
        // LoROM/32K Banks             Mode 20 (LoROM)
        match bank {
          0x00..=0x3F => {
            match addr {
              // 0x0000-0x1FFF	下位RAM	0x7E
              0x8000..=0xFFFF => self.read_rom(bank, addr),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0x40..=0x6F => self.read_rom(bank, addr),
          0x70..=0x7D => {
            match addr {
              0x0000..=0x7FFF => self.read_sram(bank, addr),
              0x8000..=0xFFFF => self.read_rom(bank, addr),
            }
          }
          0x80..=0xBF => { // バンク$00 - $3Fのミラー
            match addr {
              0x8000..=0xFFFF => self.read_rom(bank, addr),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0xC0..=0xEF => self.read_rom(bank, addr),
          0xF0..=0xFD => { // バンク$70 - $7Dのミラー
            match addr {
              0x0000..=0x7FFF => self.read_sram(bank, addr),
              0x8000..=0xFFFF => self.read_rom(bank, addr),
            }
          }
          0xFE..=0xFF => {
            match addr {
              0x0000..=0x7FFF => self.read_sram(bank, addr),
              0x8000..=0xFFFF => self.read_rom(bank, addr),
            }
          }
          _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
        }
      }
      0x1 => {
        // HiROM/64K Banks             Mode 21 (HiROM)
        match bank {
          0x00..=0x1F => {
            match addr {
              // 0x0000-0x1FFF	下位RAM => bus.rsで実装
              0x8000..=0xFFFF => self.read_rom(bank, addr),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0x20..=0x3F => {
            match addr {
              // 0x0000-0x1FFF	下位RAM => bus.rsで実装
              0x6000..=0x7FFF => self.read_sram(bank, addr),
              0x8000..=0xFFFF => self.read_rom(bank, addr),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0x40..=0x7D => self.read_rom(bank, addr),
          // 0x7E => {}
          // 0x7F => {}
          //  -> bus.rsで実装。
          0x80..=0x9F => {
            // Mirror of $00–$1F
            match addr {
              0x8000..=0xFFFF => self.read_rom(bank, addr),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0xA0..=0xBF=> {
            match addr {
              0x6000..=0x7FFF => self.read_sram(bank, addr),
              0x8000..=0xFFFF => self.read_rom(bank, addr),
              _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
            }
          }
          0xC0..=0xFD => self.read_rom(bank, addr),
          0xFE..=0xFF => self.read_rom(bank, addr),
          _ => panic!("should not reach ROM: {:02X}:{:04X}", bank, addr)
        }
      }
      // 2=LoROM/32K Banks + S-DD1     Mode 22 (mappable) "Super MMC"
      // 3=LoROM/32K Banks + SA-1      Mode 23 (mappable) "Emulates Super MMC"
      // 5=HiROM/64K Banks             Mode 25 (ExHiROM)
      // A=HiROM/64K Banks + SPC7110   Mode 25? (mappable)
      mode => panic!("invalid mapping mode {:02X}", mode)
    }
  }
}
