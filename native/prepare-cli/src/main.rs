use psio::graphql::{GqlSchema,codegen,Variables};
fn main(){
 let schema = GqlSchema::from_bytes(&std::fs::read("rust/accounts-client-api/schema.bin").unwrap()).unwrap();
 for (name,query) in [("requests","{ requests { id app account codeHash size question always askedAt } }"),("trusted","{ trusted { account app since } }")]{
 let options = codegen::Options {name,visibility:"pub",scalars:&[], psio:"::psio"};
 println!("{}",codegen::rust_module(&schema,query,None,&Variables::new(),&options).unwrap());
 }}
