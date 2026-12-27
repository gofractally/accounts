// Only the id and a hint about the current user come from Home. Everything
// shown to the person is the pending record read by Accounts' own plugin.
export type PublishedReview = {
    id: string;
    app: string;
    account: string;
    folder: string;
    cid: string;
    title: string;
    summary: string;
    category: string;
    code: string[];
    schemas: string[];
};

type ReviewHost = {
    load(id: string): Promise<PublishedReview>;
    decide(account: string, id: string, allow: boolean): Promise<void>;
    onSession(stop: () => void): void;
};

const text = <K extends keyof HTMLElementTagNameMap>(tag: K, value: string) => {
    const node = document.createElement(tag);
    node.textContent = value;
    return node;
};

function valid(row: PublishedReview, id: string, user: string | null): boolean {
    if (row.id !== id || !row.account || (user && user !== row.account) || !row.app) return false;
    const prefix = "/apps/" + row.app + "/";
    if (!row.folder.startsWith(prefix) || !/^[^/]+$/.test(row.folder.slice(prefix.length))) return false;
    if (!/^b[a-z2-7]{58}$/.test(row.cid)) return false;
    if (row.code.length !== row.schemas.length || row.code.length > 2) return false;
    if (![...row.code, ...row.schemas].every((digest) => /^[0-9a-f]{64}$/.test(digest))) return false;
    return row.title ? !!row.category : !row.summary && !row.category;
}

export async function presentPublication(root: HTMLElement, search: string, host: ReviewHost): Promise<void> {
    const params = new URLSearchParams(search);
    const id = params.get("request");
    const user = params.get("user");
    let active = true;
    let deciding = false;
    const finish = (message: string) => {
        if (!active) return;
        active = false;
        root.replaceChildren(text("h1", message));
    };
    const unavailable = () => finish("This request is unavailable. Return to the requesting app and try again.");
    if (!id || !/^pub-[0-9a-f]{32}$/.test(id)) return unavailable();

    host.onSession(() => finish("Account changed. Open the release request again."));
    try {
        const row = await host.load(id);
        if (!active) return;
        if (!valid(row, id, user)) return unavailable();

        const owner = "@" + row.account;
        const effects = document.createElement("ul");
        effects.append(text("li", "Set the page entry for " + owner + " to this folder. Files asks separately before replacing /site."));
        if (row.code.length) {
            effects.append(text("li", "Authorize the exact service code for " + owner + ". This code can change the app’s data."));
        }
        if (row.code.length === 2) {
            effects.append(text("li", "Authorize the query code for " + owner + "+1. This requires an existing query account and route."));
        }
        const listing = document.createElement("section");
        if (row.title) {
            listing.append(text("h2", "Publish this App Store listing"), text("strong", row.title), text("p", row.summary), text("small", row.category));
        } else {
            effects.append(text("li", "Skip the App Store listing."));
        }
        const files = document.createElement("dl");
        const fact = (label: string, value: string) => files.append(text("dt", label), text("dd", value));
        fact("Staged folder", row.folder);
        fact("Folder content ID", row.cid);
        row.code.forEach((hash, i) => {
            const name = owner + (i ? "+1" : "");
            fact(name + " stored code SHA-256", hash);
            fact(name + " schema SHA-256", row.schemas[i]);
        });
        const controls = document.createElement("footer");
        const deny = text("button", "Decline");
        const allow = text("button", "Approve once");
        deny.id = "deny";
        allow.id = "allow";
        const decide = async (yes: boolean) => {
            if (!active || deciding) return;
            deciding = true;
            allow.disabled = deny.disabled = true;
            try {
                await host.decide(row.account, id, yes);
                finish(yes ? "Approved once. Return to @" + row.app + " to check publication." : "Release declined.");
            } catch {
                unavailable();
            }
        };
        deny.onclick = () => void decide(false);
        allow.onclick = () => void decide(true);
        controls.append(deny, allow);
        root.replaceChildren(
            text("small", "Requested by @" + row.app),
            text("h1", "Publish a release for " + owner + "?"),
            effects,
            ...(row.title ? [listing] : []),
            files,
            text("p", "This approves the code and page entry once. Files and App Store review their own changes separately."),
            controls,
        );
    } catch {
        unavailable();
    }
}
