//! Animações: mesmas curvas e durações do CSS da versão anterior.
//! Tudo é dirigido por quadro (o app redesenha a ~60 fps enquanto vivo).

use gpui::{Hsla, Rgba};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

/// `cubic-bezier(0.2, 0.8, 0.2, 1)` — a curva dos menus, modais e toasts.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// `ease` do CSS, usada nas transições de 100–180 ms.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(2) * (1.0 - t * 0.35)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn lerp_color(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    let a = Rgba::from(a);
    let b = Rgba::from(b);
    Hsla::from(Rgba {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    })
}

/// Progresso 0..1 de uma animação que começou em `start` e dura `ms`.
pub fn progress(start: Instant, ms: f32) -> f32 {
    (start.elapsed().as_secs_f32() * 1000.0 / ms).clamp(0.0, 1.0)
}

/// Suaviza um valor em direção ao alvo, como uma transição CSS.
pub fn approach(value: &mut f32, target: f32, dt: f32, ms: f32) -> bool {
    let speed = dt * 1000.0 / ms.max(1.0);
    let delta = target - *value;
    if delta.abs() < 0.001 {
        if *value != target {
            *value = target;
            return true;
        }
        return false;
    }
    let step = delta.min(speed).max(-speed);
    *value += step;
    true
}

/// Pulso do CSS (`@keyframes pulse`, 1.2 s): 1 → 0.35 → 1.
pub fn pulse(start: Instant) -> f32 {
    let phase = (start.elapsed().as_secs_f32() % 1.2) / 1.2;
    let wave = (phase * std::f32::consts::TAU).cos();
    0.675 + 0.325 * wave
}

/// Hover compartilhado: os elementos só leem, os eventos só escrevem o alvo.
/// Assim o estado de hover anima sem precisar atualizar a entidade a cada pixel.
#[derive(Clone, Default)]
pub struct Hover {
    values: Rc<RefCell<HashMap<String, f32>>>,
    targets: Rc<RefCell<HashMap<String, bool>>>,
}

impl Hover {
    pub fn value(&self, key: &str) -> f32 {
        self.values.borrow().get(key).copied().unwrap_or(0.0)
    }

    pub fn set(&self, key: impl Into<String>, on: bool) {
        self.targets.borrow_mut().insert(key.into(), on);
    }

    /// Avança todas as transições de hover (100–140 ms, como no CSS).
    pub fn step(&self, dt: f32) {
        let mut values = self.values.borrow_mut();
        let targets = self.targets.borrow();
        for (key, target) in targets.iter() {
            let target = if *target { 1.0 } else { 0.0 };
            // a chave só é copiada quando ela aparece pela primeira vez
            match values.get_mut(key) {
                Some(value) => {
                    approach(value, target, dt, 120.0);
                }
                None => {
                    approach(values.entry(key.clone()).or_insert(0.0), target, dt, 120.0);
                }
            }
        }
    }
}
