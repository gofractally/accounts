import VerifyK1 from "./reference/VerifyK1.toml?raw";
import VerifyR1 from "./reference/VerifyR1.toml?raw";
import VerifyP384 from "./reference/VerifyP384.toml?raw";
import VerifyMlDsa from "./reference/VerifyMlDsa.toml?raw";
import VerifyFalcon from "./reference/VerifyFalcon.toml?raw";

// Original package manifests, pinned to the same Psibase snapshot as the page.
export const manifests: Record<string, string> = {
    "packages/system/VerifyK1": VerifyK1,
    "packages/system/VerifyR1": VerifyR1,
    "packages/system/VerifyP384": VerifyP384,
    "packages/system/VerifyMlDsa": VerifyMlDsa,
    "packages/system/VerifyFalcon": VerifyFalcon,
};
