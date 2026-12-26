import bytes0 from "../ui/src/fixtures/requests.nobody.answer.bin?bytes";
import bytes1 from "../ui/src/fixtures/requests.none.answer.bin?bytes";
import bytes2 from "../ui/src/fixtures/requests.request.bin?bytes";
import bytes3 from "../ui/src/fixtures/requests.two.answer.bin?bytes";
import bytes4 from "../ui/src/fixtures/trusted.one.answer.bin?bytes";
import bytes5 from "../ui/src/fixtures/trusted.request.bin?bytes";

const files: Record<string, Uint8Array> = {
    "requests.nobody.answer": bytes0,
    "requests.none.answer": bytes1,
    "requests.request": bytes2,
    "requests.two.answer": bytes3,
    "trusted.one.answer": bytes4,
    "trusted.request": bytes5,
};

export function fixture(name: string): Uint8Array {
    if (!Object.hasOwn(files, name)) throw new Error("Unknown fixture " + name);
    return files[name].slice();
}
