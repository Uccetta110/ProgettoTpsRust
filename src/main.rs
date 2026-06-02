use macroquad::prelude::*;
use sysinfo::{get_current_pid, System};
use std::time::Instant;

// Documentazione: https://macroquad.rs/docs/

#[derive(Clone)]
enum ParticlesShape {
    cerchio,
    quadrato,
    rettangolo,
    triangolo,
}

#[derive(Clone, PartialEq)]
enum ParticlesTypes {
    particella_normale,
    particella_scia,
    particella_esplosione,  
    effetto_scia,
    effetto_esplosione,
}

#[derive(Clone)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32, // velocità orizzontale
    vy: f32, // velocità verticale
    h: f32, // altezza
    l: f32, // larghezza
    rotation: f32, // rotazione in gradi
    shape: ParticlesShape,
    type_: ParticlesTypes,
    life: f32, // vita rimasta
    max_life: f32,
    color: Color, 
}

impl Particle {
    fn new(x: f32, y: f32) -> Self {
        Particle {
            x,
            y,
            vx: (::rand::random::<f32>() - 0.5) * 50.0, 
            vy: (::rand::random::<f32>() - 0.5) * 50.0,
            h: 30.0,
            l: 30.0,
            rotation: 0.0,
            shape: match ::rand::random::<u8>() % 4 {
                0 => ParticlesShape::cerchio,
                1 => ParticlesShape::quadrato,
                2 => ParticlesShape::rettangolo,
                _ => ParticlesShape::triangolo,
            },
            type_: match ::rand::random::<u8>() % 3 {
                0 => ParticlesTypes::particella_normale,
                1 => ParticlesTypes::particella_scia,
                _ => ParticlesTypes::particella_esplosione,
            },
            life: 1.0,
            max_life: 1.0,
            color: Color::new(
                ::rand::random::<f32>(),
                ::rand::random::<f32>(),
                ::rand::random::<f32>(),
                1.0,
            ),
        }
    }

    fn new_custom(x: f32, y: f32, shape: ParticlesShape, color: Color, life: f32, vx: f32, vy: f32, h: f32, l: f32, rotation: f32, type_: ParticlesTypes) -> Self {
        Particle {
            x,
            y,
            vx,
            vy,
            h,
            l,
            rotation,
            shape,
            type_,
            life,
            max_life: life,
            color,
        }
    }

    fn update(&mut self, delta_time: f32) -> Option<Particle> {
        
        if self.x - self.l / 2.0 < 0.0 || self.x + self.l / 2.0 > screen_width() {
            self.vx = -self.vx;
        }
        if self.y - self.h / 2.0 < 0.0 || self.y + self.h / 2.0 > screen_height() {
            self.vy = -self.vy;
        }
        self.x += self.vx * delta_time;
        self.y += self.vy * delta_time;

        // Effetto explosion bello
        if self.type_ == ParticlesTypes::effetto_esplosione {
            self.l += 10.0 * delta_time;
            self.h += 10.0 * delta_time;
            self.rotation += 90.0 * delta_time;
        }
        
        self.life -= delta_time / 10.0; 

        // Dissolvenza powerpoint
        if self.type_ == ParticlesTypes::effetto_scia {
            self.color.a = (self.life / self.max_life)/10.0;
        }
        else if self.type_ == ParticlesTypes::effetto_esplosione {
            self.color.a = ((self.life / self.max_life)).clamp(0.0, 1.0);
        }
        else if self.type_ == ParticlesTypes::particella_esplosione {
            self.color.a = ((self.life / self.max_life) * 10.0).clamp(0.0, 1.0);
        }
        else {
            self.color.a = ((self.life / self.max_life) * 10.0).clamp(0.0, 1.0);
        }

        // Rotazione 
        if self.type_ != ParticlesTypes::effetto_scia && self.type_ != ParticlesTypes::effetto_esplosione {
            if self.vx > 0.0 {
                self.rotation += 10.0 * delta_time;
            } else {
                self.rotation -= 10.0 * delta_time;
            }
            if self.rotation >= 360.0 {
                self.rotation = 0.0;
            }
        }

        // Scia
                if self.type_ == ParticlesTypes::particella_scia && self.life % 0.01 < delta_time {
            return Some(Particle::new_custom(self.x, self.y, self.shape.clone(), self.color, self.life, 0.0, 0.0, self.h * 0.8, self.l * 0.8, self.rotation, ParticlesTypes::effetto_scia));
        }

        None
    }

    fn is_dead(&self) -> bool {
        self.life <= 0.0
    }
}

fn draw_particle_glow(particle: &Particle, color: Color) {
    let glow = Color::new(color.r, color.g, color.b, color.a * 0.22);
    let is_effect = particle.type_ == ParticlesTypes::effetto_scia || particle.type_ == ParticlesTypes::effetto_esplosione;
    let glow_scale = if is_effect { 2.2 } else { 1.45 };

    match particle.shape {
        ParticlesShape::cerchio => {
            if particle.type_ != ParticlesTypes::effetto_scia {draw_circle(particle.x, particle.y, particle.l / 2.0 * glow_scale, glow);}
            draw_circle(particle.x, particle.y, particle.l / 2.0, color);
        }
        ParticlesShape::quadrato | ParticlesShape::rettangolo => {
             if particle.type_ != ParticlesTypes::effetto_scia {draw_rotated_rect(particle.x, particle.y, particle.l * glow_scale, particle.h * glow_scale, particle.rotation, glow);}
            draw_rotated_rect(particle.x, particle.y, particle.l, particle.h, particle.rotation, color);
        }
        ParticlesShape::triangolo => {
             if particle.type_ != ParticlesTypes::effetto_scia {draw_rotated_triangle(particle.x, particle.y, particle.l * glow_scale, particle.h * glow_scale, particle.rotation, glow);}
            draw_rotated_triangle(particle.x, particle.y, particle.l, particle.h, particle.rotation, color);
        }
    }
}

fn spawn_click_burst(x: f32, y: f32) -> Vec<Particle> {
    let mut spawned = Vec::new();

    spawned.push(Particle::new_custom(
        x,
        y,
        ParticlesShape::cerchio,
        Color::new(1.0, 0.95, 0.75, 1.0),
        0.25,
        0.0,
        0.0,
        24.0,
        24.0,
        0.0,
        ParticlesTypes::effetto_esplosione,
    ));

    for index in 0..26 {
        let angle = index as f32 / 26.0 * std::f32::consts::TAU;
        let speed = 120.0 + (::rand::random::<f32>() * 260.0);
        let spread = (::rand::random::<f32>() - 0.5) * 0.9;
        let vx = angle.cos() * speed + spread * 90.0;
        let vy = angle.sin() * speed + spread * 90.0;
        let size = 10.0 + ::rand::random::<f32>() * 20.0;
        let color = Color::new(
                ::rand::random::<f32>(),
                ::rand::random::<f32>(),
                ::rand::random::<f32>(),
                1.0,
            );

        spawned.push(Particle::new_custom(
            x,
            y,
            if index % 5 == 0 {
                ParticlesShape::triangolo
            } else if index % 3 == 0 {
                ParticlesShape::rettangolo
            } else {
                ParticlesShape::quadrato
            },
            color,
            0.95 + ::rand::random::<f32>() * 0.8,
            vx,
            vy,
            size * 0.75,
            size,
            angle.to_degrees(),
            ParticlesTypes::particella_esplosione,
        ));

        if index % 2 == 0 {
            spawned.push(Particle::new_custom(
                x,
                y,
                            if index % 4 == 0 {
                ParticlesShape::triangolo
            } else if index % 2 == 0 {
                ParticlesShape::rettangolo
            } else {
                ParticlesShape::quadrato
            },
                Color::new(color.r, color.g, color.b, 1.0),
                1.0,
                vx * 0.35,
                vy * 0.35,
                size * 0.45,
                size * 0.45,
                0.0,
                ParticlesTypes::particella_scia,
            ));
        }
    }

    spawned
}

fn draw_rotated_rect(x: f32, y: f32, w: f32, h: f32, rotation_deg: f32, color: Color) {
    let hw = w / 2.0;
    let hh = h / 2.0;
    let rad = rotation_deg.to_radians();
    let (s, c) = rad.sin_cos();

    let mut pts = [
        Vec2::new(-hw, -hh),
        Vec2::new(hw, -hh),
        Vec2::new(hw, hh),
        Vec2::new(-hw, hh),
    ];

    for p in &mut pts {
        let rx = p.x * c - p.y * s;
        let ry = p.x * s + p.y * c;
        *p = Vec2::new(rx + x, ry + y);
    }

    draw_triangle(pts[0], pts[1], pts[2], color);
    draw_triangle(pts[0], pts[2], pts[3], color);
}

fn draw_rotated_triangle(x: f32, y: f32, w: f32, h: f32, rotation_deg: f32, color: Color) {
    let hw = w / 2.0;
    let hh = h / 2.0;
    let rad = rotation_deg.to_radians();
    let (s, c) = rad.sin_cos();

    let mut pts = [
        Vec2::new(0.0, -hh),
        Vec2::new(-hw, hh),
        Vec2::new(hw, hh),
    ];

    for p in &mut pts {
        let rx = p.x * c - p.y * s;
        let ry = p.x * s + p.y * c;
        *p = Vec2::new(rx + x, ry + y);
    }

    draw_triangle(pts[0], pts[1], pts[2], color);
}

#[macroquad::main("Rust")]
async fn main() {
    let mut counter: u32 = 0;
    let mut particles: Vec<Particle> = Vec::new();
    let mut particles_num: u32;
    let mut last_time = Instant::now();

    // ========================= System info =========================
    let pid = get_current_pid().expect("failed to get current process id");
    let mut system = System::new_all();

    loop {
        // ========================= RAM usage =========================
        system.refresh_process(pid);
        let memory_bytes = system.process(pid).map(|process| process.memory()).unwrap_or(0);
        let memory_mb = memory_bytes as f64 / 1_000_000.0;

        clear_background(BLACK);



        // ========================= Mouse click =========================
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            println!("Click sinistro a: {}, {}", x, y);
            particles.extend(spawn_click_burst(x, y));
            /*
            for _ in 0..10 {
                particles.push(Particle::new(x, y));
            }*/
        }

        // ========================= Particelle =========================
        let now = Instant::now();
        let delta_time = now.duration_since(last_time).as_secs_f32();
        last_time = now;
        let mut spawned: Vec<Particle> = Vec::new();
        
        for particle in &mut particles {
            if let Some(p) = particle.update(delta_time) {
                spawned.push(p);
            }
            if particle.is_dead() && particle.type_ == ParticlesTypes::particella_esplosione {
                // Quando una particella esplosione muore, crea sub-particelle a effetto esplosione (Condiviso)
                for _ in 0..5 {
                    spawned.push(Particle::new_custom(
                        particle.x, 
                        particle.y, 
                        particle.shape.clone(), 
                        WHITE, 
                        0.2, 
                        (::rand::random::<f32>() - 0.5) * 500.0, 
                        (::rand::random::<f32>() - 0.5) * 500.0, 
                        particle.h * 0.3, 
                        particle.l * 0.3, 
                        particle.rotation, 
                        ParticlesTypes::effetto_esplosione
                    ));
                }
            }
        }
        
        particles.extend(spawned);
        particles.retain(|p| !p.is_dead());
        
        // Disegno sul canvas della particella
        for particle in &particles {
            let color = Color::new(particle.color.r, particle.color.g, particle.color.b, particle.color.a);
            draw_particle_glow(particle, color);
        }
        particles_num = particles.len() as u32;

        let mut dumb_length: u16 = 0;
        match particles_num{
            0..999=> dumb_length = 400,
            1000..99999=> dumb_length = 450,
            10000..999999=> dumb_length = 470,
            100000..9999999=> dumb_length = 500,
            1000000..99999999=> dumb_length = 530,
            _=> dumb_length = screen_width() as u16,
        }
        draw_rectangle(0.0, 0.0, dumb_length as f32, 170.0, RED);

        draw_text(&format!("RAM: {:.2} MB", memory_mb), 20.0, 95.0, 60.0, DARKGRAY);
        counter += 1;
        draw_text(&counter.to_string(), 20.0, 50.0, 60.0, DARKGRAY);
        
        draw_text(&format!("Particles: {}", particles_num), 20.0, 140.0, 60.0, DARKGRAY);

        next_frame().await
    }
}