mod algorithms;
mod app;
mod components;
mod lessons;
mod library;
mod motion;
mod pages;
mod theme;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
