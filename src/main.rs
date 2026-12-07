use iz80::*;
use eframe::egui;
use egui::ColorImage;

struct Pc6001Machine {
    mem: [u8; 65536],
    basicrom: Vec<u8>,
    cgrom: Vec<u8>,
    vram_address : u16,
    irq_vector_queue: Vec<u8>,  // 割り込みベクの番号　同時に割り込みが発生した時は貯める
    irq_active: bool, //INT ピンの状態
}

impl Pc6001Machine {
    fn new() -> Self { 
        let basicrom = std::fs::read("BASICROM.60").expect("BASICROM.60 ファイルが読み込めません");
        let cgrom = std::fs::read("CGROM60.60",).expect("CGROM60.60 ファイルが読み込めません");
        Self {
            mem:[0;65536],
            basicrom,
            cgrom,
            vram_address: 0xe000,
            irq_vector_queue: Vec::with_capacity(5),
            irq_active: false,
        }
    }

// **********************************************
//       256x192のピクセル配列（Color32）を生成する        
// **********************************************
    fn render_screen(&self, buffer: &mut [egui::Color32]) {
        // PC-6001の緑色と黒色（標準テキスト画面の色）
        let color_fg = egui::Color32::from_rgb(52, 254, 66);   // 緑
        let color_bg = egui::Color32::from_rgb(21, 118, 33);    // 暗い緑（黒）

        // 32文字 × 16行のループ
        for row in 0..16 {
            for col in 0..32 {
                let offset :usize= row * 32 + col;
                // テキストVRAMは 0xE200 から（起動時の設定によって変わる場合があります）
                let char_code = self.mem[self.vram_address as usize + 0x200 + offset] as usize;
                // アトリビュート（反転表示などの情報）
                let attr = self.mem[self.vram_address as usize +0 + offset];
                let is_invert = (attr & 0x01) != 0; // 簡易的な反転判定

                // 1文字は 8x12 ドット（CGROMは1文字16バイト確保されている）
                for y in 0..12 {
                    let font_idx = char_code * 16 + y;
                    let font_line = if font_idx < self.cgrom.len() {
                        self.cgrom[font_idx]
                    } else {
                        0
                    };

                    for x in 0..8 {
                        let bit = (font_line >> (7 - x)) & 1;
                        let is_pixel_on = if is_invert { bit == 0 } else { bit == 1 };

                        let px = col as usize * 8 + x;
                        let py = row as usize * 12 + y;
                        buffer[py * 256 + px] = if is_pixel_on { color_fg } else { color_bg };
                    }
                }
            }
        }
    }    
}

// **********************************************
//              メモリ・i/O バス
// **********************************************
impl Machine for Pc6001Machine {
    fn peek(&mut self, address: u16) -> u8 {
        if address >=0xc000 {
            self.mem[address as usize]
        }else if address <= 0x3FFF {
            self.basicrom[ address as usize]
        }else {
            0xff
        }  
    }

    fn poke(&mut self, address: u16, value: u8) {
        if address >= 0xc000 {
            self.mem[address as usize] = value;
        }
    }
    fn port_in(&mut self, address: u16) -> u8 {
        match address & 0xFF {  // 下位8ビットだけ見る場合が多い
            0x00 => { /* キーボードなど */ 0xFF },
            0xA0 => { /* PSG データ読み出し */ 0 },
            _ => 0xFF,  // 未使用ポート
        }
    }

    fn port_out(&mut self, address: u16, value: u8) {
        match address & 0xFF {
            0xA0 => { /* PSG レジスタ選択 */ },
            0xA1 => { /* PSG データ書き込み */ },
            0xB0 => { let b0 = value;
                     self.vram_address = match (b0 >> 1)& 3 {
                        0 => 0xc000,
                        1 => 0xe000,
                        2 => 0x8000,
                        3 => 0xA000,
                        _ => 0xc000,
                       }
                     }
            _ => {},
        }
    }
    fn set_irq_vector(&mut self, value:u8) {
        self.irq_vector_queue.push( value);
        self.irq_active = true; // ベクタがセットされたら、INTをtrueにあげる
    }
    fn get_irq_vector(&mut self)-> u8 {
        let mut value = 0xFF;
        if !self.irq_vector_queue.is_empty() {
            value = self.irq_vector_queue.remove(0);
            
            if self.irq_vector_queue.is_empty() {   //キュー空になったらINTをF亜ls絵戻す
                self.irq_active = false;
            }
            
        }else {
            self.irq_active = false;
        }
     value
    }
}

// **********************************************
//      GUIアプリ全体の状態を管理する構造体
// **********************************************
struct EmuApp {
    machine: Pc6001Machine,
    cpu: Cpu,
    is_running: bool,
    texture: Option<egui::TextureHandle>,
    color_image: egui::ColorImage,
    timer_2ms_counter: u64,
}

impl EmuApp {
    fn new() -> Self {
        let machine = Pc6001Machine::new();
        let mut cpu = Cpu::new();

        cpu.registers().set_pc(0);

        Self {
            machine,
            cpu,
            is_running: true, // 起動後すぐに動かす場合は true
            texture: None,
            color_image: egui::ColorImage::new([256, 192], vec![egui::Color32::BLACK; 256 * 192]),
            timer_2ms_counter: 0,
        }
    }
}



// **********************************************
//              GUI
// **********************************************
impl eframe::App for EmuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        const CPU_CLOCK_HZ: u64 = 3_993_600; // CPUの速度
        const CYCLES_PER_FRAME: u64 = CPU_CLOCK_HZ /60;
        const CYCLES_PER_2MS: u64 =  CPU_CLOCK_HZ /500;

        // 1. CPUの実行
        if self.is_running {
            let target_cycles = self.cpu.cycle_count() + CYCLES_PER_FRAME;

            while self.cpu.cycle_count() < target_cycles {
                // INT ピンの状態をCPUに知らせる
                self.cpu.signal_interrupt( self.machine.irq_active);

                let prev_cycles = self.cpu.cycle_count();
                self.cpu.execute_instruction(&mut self.machine);
                self.machine.poke(0xfeca, 0x0);
                let elapsed_cycles = self.cpu.cycle_count() - prev_cycles;

                // 2ms timer カウンターを追加
                self.timer_2ms_counter += elapsed_cycles;

                if self.timer_2ms_counter >= CYCLES_PER_2MS {
                    self.timer_2ms_counter -= CYCLES_PER_2MS;
                    // ベクター番号を設定する
                    self.machine.set_irq_vector(6);

                }
            }
            ui.ctx().request_repaint();
        }

        // 2. VRAMからピクセルバッファへ描画し、テクスチャに転送
        self.machine.render_screen(&mut self.color_image.pixels);

        let texture = self.texture.get_or_insert_with(|| {
            ui.ctx().load_texture(
                "pc6001_screen",
                self.color_image.clone(),
                egui::TextureOptions::NEAREST,
            )
        });
        texture.set(self.color_image.clone(), egui::TextureOptions::NEAREST);

        // 3. UIの構築（画面表示もこのパネルの中に書く）
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("PC-6001 Emulator");

            ui.horizontal(|ui| {
                if ui.button(if self.is_running { "一時停止" } else { "再開" }).clicked() {
                    self.is_running = !self.is_running;
                }
                if ui.button("1ステップ実行").clicked() {
                    self.cpu.execute_instruction(&mut self.machine);
                }
            });
            // エミュレータの画面を表示（2倍サイズ: 512x384）
            ui.image((texture.id(), egui::vec2(512.0, 384.0)));

            ui.separator();

            let regs= self.cpu.registers();
            let pc = regs.pc();
            let af = regs.get16(Reg16::AF);
            let bc = regs.get16(Reg16::BC);
            let de = regs.get16(Reg16::DE);
            let hl = regs.get16(Reg16::HL);
            let sp = regs.get16(Reg16::SP);
            //let bc = self.cpu.registers().bc();
            ui.horizontal(|ui| {
                ui.label(format!("PC: {:04X}", pc));
                ui.label(format!("AF: {:04X}", af));
                ui.label(format!("BC: {:04X}", bc));
                ui.label(format!("DE: {:04X}", de));
                ui.label(format!("HL: {:04X}", hl));
                ui.label(format!("SP: {:04X}", sp));
                ui.label(format!("Cycle: {}", self.cpu.cycle_count()));
            });
            ui.separator();

        });
    }
}

// **********************************************
//          スタートアップ
// **********************************************
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "PC-6001 Emulator",
        options,
        Box::new(|_cc| Ok(Box::new(EmuApp::new()))),
    )
}
