// Janela do console escondida no Windows em build de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    som_poetico_gestao_lib::run()
}
