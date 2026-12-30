//! Minecraft Ultra 360: controle, tempo, dados salvos e telas. Só `console.rs` fala com o Xbox; o resto roda e é testado no PC.
#![cfg_attr(not(test), no_std)]
extern crate alloc;

pub mod aloca;
pub mod brilho;
pub mod video; pub mod sodio; pub mod longe; pub mod vigia;
#[allow(dead_code)]
pub mod passeio;
pub mod config;
#[cfg(all(not(test), target_arch = "powerpc"))]
mod console;
#[cfg(all(not(test), target_arch = "powerpc"))]
mod cenario;
#[cfg(all(not(test), target_arch = "powerpc"))]
mod gpu;
pub mod cena;
pub mod gpu_medida;
pub mod bichos;
pub mod fnaf;
pub mod biomas;
pub mod blocos;
pub mod formas;
pub mod tabela;
pub mod redstone;
pub mod natural; pub mod chat; pub mod comandos; pub mod coisas; pub mod bote; pub mod oceano; pub mod clima; pub mod nomes;
pub mod som;
pub mod anima;
pub mod luz; pub mod malha; pub mod oficina; pub mod morro;
pub mod mundo;
pub mod particulas;
pub mod plantio;
pub mod reserva;
pub mod ruidos;
pub mod corpo;
pub mod criativo;
pub mod ia;
pub mod gerador;
pub mod subsolo;
pub mod tex;
pub mod gui;
pub mod mat4;
pub mod horizon {
    //! Trechos do Horizon copiados por `tools/importa_horizon.py`.
    pub mod pad;
    pub mod relogio;
    pub mod ruido;
    pub mod sorte;
}
pub mod hud;
pub mod itens; pub mod extras; pub mod combate;

pub mod menu;
pub mod mobs;
pub mod modelo;
pub mod inventario;
pub mod jogador;
pub mod jogo;
mod mat;
pub mod salvo;
pub mod sessao;
pub mod skins;
#[cfg(test)]
mod skins_dados;
pub mod telas;
pub mod vida;
