// rs-vips links these libraries by name. Only query their paths, since Homebrew's
// vips.pc can list private static dependencies that pkgconf cannot resolve.
fn main() {
    for package in ["vips >= 8.15", "glib-2.0", "gobject-2.0"] {
        let dir = pkg_config::get_variable(package, "libdir")
            .unwrap_or_else(|e| panic!("cannot locate {package}: {e}"));
        println!("cargo:rustc-link-search=native={dir}");
    }
}
