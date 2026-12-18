use leptos::prelude::*;
use lumora_vault_ui::app::App;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
