import { presentRequest } from "../ui/src/request-review";
import { presentPublication, type PublishedReview } from "../ui/src/publication";

type Case = (name: string, body: () => Promise<void>) => void;
type Equal = (actual: unknown, expected: unknown) => void;
const id = "pub-" + "a".repeat(32);
const owner = "alice";
const request = "?request=" + id + "&user=" + owner;
const folder = "/apps/pside/app-123";
const cid = "bafy" + "a".repeat(55);
const pages: PublishedReview = { id, app: "pside", account: owner, folder, cid, code: [], schemas: [], title: "", summary: "", category: "" };
const full: PublishedReview = {
    ...pages,
    code: ["1".repeat(64), "2".repeat(64)],
    schemas: ["3".repeat(64), "4".repeat(64)],
    title: "<img src=x>",
    summary: "Organize the next release",
    category: "Tools",
};

function scene(row = pages, query = request, rejected = false) {
    const root = document.createElement("main");
    const calls: string[] = [];
    const decisions: [string, string, boolean][] = [];
    let change = () => {};
    const ready = presentPublication(root, query, {
        load: async (key) => {
            calls.push(key);
            return row;
        },
        onSession: (stop) => { change = stop; },
        decide: async (account, key, allow) => {
            decisions.push([account, key, allow]);
            if (rejected) throw new Error("expired");
        },
    });
    const button = (control: string) => root.querySelector<HTMLButtonElement>("#" + control)!;
    return { root, calls, decisions, ready, button, signOut: () => change() };
}

// The same cases run in PsiDE's real browsers and in the platform's Vitest suite.
export function publicationCases(it: Case, equal: Equal) {
    it("shows the exact folder and sender for a pages-only release and sends an explicit decline", async () => {
        const s = scene(pages, request + "&app=someone&account=bob&title=surprise");
        await s.ready;
        for (const item of ["@alice", "@pside", folder, cid, "Skip the App Store listing"]) {
            equal(s.root.textContent?.includes(item), true);
        }
        for (const item of ["someone", "bob", "surprise", "SHA-256", "+1"]) equal(s.root.textContent?.includes(item), false);
        equal(s.calls, [id]);
        s.button("deny").click();
        await Promise.resolve();
        equal(s.decisions, [[owner, id, false]]);
        equal(s.root.textContent, "Release declined.");
    });

    it("shows both code and schema hashes, query routing, and the listing as plain text, then approves once", async () => {
        const s = scene(full);
        await s.ready;
        for (const label of ["@alice+1", "route", ...full.code, ...full.schemas, full.title, full.summary, full.category]) {
            equal(s.root.textContent?.includes(label), true);
        }
        equal(s.root.querySelector("img"), null);
        const approve = s.button("allow");
        const deny = s.button("deny");
        approve.click();
        deny.click();
        approve.click();
        await Promise.resolve();
        equal(s.decisions, [[owner, id, true]]);
        equal(s.root.querySelector("button"), null);
        equal(s.root.textContent?.startsWith("Approved once"), true);
    });

    it("rejects an unrelated id or user, a substituted folder and malformed review data", async () => {
        const invalid = scene(pages, "?request=other");
        await invalid.ready;
        equal(invalid.calls, []);
        for (const edit of [
            { id: id + "1" }, { account: "bob" }, { folder: "/apps/other/data" }, { folder: folder + "/unsafe" },
            { cid: "" }, { code: [full.code[0]] }, { code: ["xyz"], schemas: [full.schemas[0]] },
            { title: "missing category" },
        ]) {
            const s = scene({ ...pages, ...edit });
            await s.ready;
            equal(s.root.querySelector("button"), null);
            equal(s.root.textContent?.includes("unavailable"), true);
        }
    });

    it("clears the review immediately on an account switch, including while loading", async () => {
        const early = scene(full);
        early.signOut();
        await early.ready;
        equal(early.root.querySelector("button"), null);
        equal(early.root.textContent?.includes(full.summary), false);
        const s = scene(full);
        await s.ready;
        const button = s.button("allow");
        s.signOut();
        button.click();
        equal(s.decisions, []);
        equal(s.root.textContent?.includes(cid), false);
    });

    it("does not report success for an expired approval", async () => {
        const s = scene(full, request, true);
        await s.ready;
        s.button("allow").click();
        await Promise.resolve();
        equal(s.root.textContent?.includes("unavailable"), true);
        equal(s.root.querySelector("button"), null);
    });

    it("keeps ordinary page and code approvals separate and only shows the requested row", async () => {
        const key = "f".repeat(32);
        for (const kind of ["code", "page", "gone"]) {
            const root = document.createElement("main");
            const calls: unknown[] = [];
            const row = { app: "editor", id: key, account: owner, askedAt: 1 };
            presentRequest(root, key, owner, {
                watchRequests: (onItem) => {
                    onItem({ pending: false, followed: true, data: [{
                        ...row, id: kind === "code" ? key : "other", codeHash: full.code[0],
                        size: 42, question: "Replace code?", always: "Remember code approval",
                    }] });
                    return () => {};
                },
                watchPageRequests: (onItem) => {
                    onItem({ pending: false, followed: true, data: [{
                        ...row, id: kind === "page" ? key : "different", note: "Removal",
                        folderId: "", question: "Take pages down?", always: "",
                    }] });
                    return () => {};
                },
                onSession: () => () => {},
                decide: async (...args) => { calls.push(args); },
            });
            if (kind === "gone") {
                equal(root.querySelector("button"), null);
                continue;
            }
            equal(root.textContent?.includes("Replace code?"), kind === "code");
            equal(root.textContent?.includes("Take pages down?"), kind === "page");
            const remember = root.querySelector("input");
            equal(!!remember, kind === "code");
            if (remember) remember.checked = true;
            root.querySelector<HTMLButtonElement>("#allow")!.click();
            await Promise.resolve();
            equal(calls, [[owner, key, true, kind === "code"]]);
        }
    });
}
