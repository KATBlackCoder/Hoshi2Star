fn main() {
    if std::env::var_os("CARGO_FEATURE_CLI").is_some() {
        follow_the_page();
    }
    tauri_build::build()
}

/// Compile `hoshi2star-cli` again when its page changes (plan WB, WB-D9). The
/// files inside the program are followed by the compiler; new ones, or a page
/// built for the first time, only by watching the folder. A folder that is not
/// there would count as changed at every build: it is created, empty.
fn follow_the_page() {
    let page = "../dist-web";
    if let Err(error) = std::fs::create_dir_all(page) {
        println!("cargo:warning=cannot create {page}: {error}");
        return;
    }
    println!("cargo:rerun-if-changed={page}");
}
