extern crate embed_resource;

fn main() {
    embed_resource::compile("include/resources.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
}
