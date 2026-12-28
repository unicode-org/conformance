#[path = "../common/print_icu4x_versions_2_4.rs"]
mod print_icu4x_versions_2_4;

#[path = "../common/print_modern_locales.rs"]
mod print_modern_locales;

pub fn main() {
    print_icu4x_versions_2_4::main();
    print_modern_locales::main();
}
