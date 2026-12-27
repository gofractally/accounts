import type { Asking, AskingPages, Live, Stop } from "./hooks";

type RequestHost = {
    watchRequests(onItem: (item: Live<Asking[]>) => void): Stop;
    watchPageRequests(onItem: (item: Live<AskingPages[]>) => void): Stop;
    decide(account: string, id: string, allow: boolean, always: boolean): Promise<void>;
    onSession(stop: () => void): Stop;
};

// Code-only and page-only approvals share Home's approval address. Never
// substitute a different pending request when the requested one is gone.
export function presentRequest(root: HTMLElement, id: string, user: string | null, host: RequestHost): void {
    const stops: Stop[] = [];
    let code: Asking[] | undefined;
    let pages: AskingPages[] | undefined;
    let busy = false;
    let active = true;
    let version = 0;
    const finish = (message: string) => {
        if (!active) return;
        active = false;
        root.textContent = message;
        stops.forEach((stop) => stop());
    };
    const unavailable = () => finish("This request is no longer available.");
    const draw = () => {
        if (!active || busy || !code || !pages) return;
        const match = [...code, ...pages].filter((row) => row.id === id);
        const row = match[0];
        if (match.length !== 1 || !row.account || (user && user !== row.account)) return unavailable();

        const shown = ++version;
        const question = document.createElement("h1");
        question.textContent = row.question;
        const details = document.createElement("p");
        details.textContent = "codeHash" in row
            ? "Size stated for the code " + row.size + " bytes. Stored code SHA-256 " + row.codeHash
            : row.note + (row.folderId ? " Folder content ID " + row.folderId : "");
        const always = document.createElement("input");
        always.type = "checkbox";
        const label = document.createElement("label");
        label.append(always, " ", row.always);
        const bar = document.createElement("footer");
        const allow = document.createElement("button");
        const deny = document.createElement("button");
        allow.id = "allow";
        deny.id = "deny";
        allow.textContent = "Allow";
        deny.textContent = "Decline";
        const answer = async (yes: boolean) => {
            if (!active || busy || shown !== version) return;
            busy = true;
            deny.disabled = allow.disabled = always.disabled = true;
            try {
                await host.decide(row.account, id, yes, yes && !!row.always && always.checked);
                finish(yes ? "Request approved." : "Request declined.");
            } catch {
                unavailable();
            }
        };
        allow.onclick = () => void answer(true);
        deny.onclick = () => void answer(false);
        bar.append(deny, allow);
        root.replaceChildren(question, details, ...(row.always ? [label] : []), bar);
    };
    const keep = (stop: Stop) => active ? stops.push(stop) : stop();
    keep(host.onSession(() => finish("Account changed. Open the request again.")));
    keep(host.watchRequests((item) => {
        if (item.error) return unavailable();
        if (item.data) code = item.data;
        draw();
    }));
    keep(host.watchPageRequests((item) => {
        if (item.error) return unavailable();
        if (item.data) pages = item.data;
        draw();
    }));
}
