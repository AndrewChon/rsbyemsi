extern crate embed_resource;
use windows_bindgen::builder;

fn main() {
    builder()
        .filter("MsiOpenDatabaseW")
        .filter("MsiDatabaseOpenViewW")
        .filter("MsiViewExecute")
        .filter("MsiViewFetch")
        .filter("MsiRecordGetStringW")
        .filter("MsiViewClose")
        .filter("MsiCloseHandle")
        .filter("MsiEnumRelatedProductsW")
        .write();

    embed_resource::compile("include/resources.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
