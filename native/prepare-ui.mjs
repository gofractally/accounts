// Optional maintainer command. The editor never runs project JavaScript at build time.
import {readFile, writeFile} from "node:fs/promises";
import {resolve, join} from "node:path";
import {pathToFileURL} from "node:url";

if(!process.argv[2]) throw Error("Pass the path to a PsiDE SDK directory");
const path = join(resolve(process.argv[2]),"sdk/pql/pql-prepare.js");
const {loadSchema,prepareArtifact} = await import(pathToFileURL(path));
const schema = loadSchema(new Uint8Array(await readFile("rust/accounts-client-api/schema.bin")));
for (const name of ["requests","trusted","page-requests","trusted-pages"]) {
  const text = await readFile("ui/src/queries/"+name+".graphql","utf8");
  const module = "export default "+JSON.stringify(prepareArtifact(schema,text))+";\n";
  await writeFile("ui/src/generated/"+name+".ts",module);
}
