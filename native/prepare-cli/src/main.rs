use psio::graphql::{codegen, GqlSchema, Variables};
fn main() {
    let schema =
        GqlSchema::from_bytes(&std::fs::read("rust/accounts-client-api/schema.bin").unwrap())
            .unwrap();
    for (name, query) in [
        (
            "requests",
            "{ requests { id app account codeHash size question always askedAt } }",
        ),
        ("trusted", "{ trusted { account app since } }"),
        (
            "page_requests",
            "{ pageRequests { id app account question note always folderId askedAt } }",
        ),
        (
            "trusted_pages",
            "{ trustedPages { account app kind since } }",
        ),
    ] {
        let options = codegen::Options {
            name,
            visibility: "pub",
            scalars: &[],
            psio: "::psio",
        };
        println!(
            "{}",
            codegen::rust_module(&schema, query, None, &Variables::new(), &options).unwrap()
        );
    }
}
