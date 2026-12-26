/** What the node's library says of Home, and what the live hooks asked of it. */
export const inHome = {
    leaving: false,
    framed: false,
    asked: [] as string[],
    route: undefined as ((path: string) => void) | undefined,
    /** The live queries the live hooks opened, and the calls they made. */
    opened: [] as { query: Uint8Array; onItem: (item: unknown) => void; stopped: boolean }[],
    called: [] as string[],
};

export type LiveItem = { block: number; pending: boolean; followed: boolean; answer: Uint8Array };
export type State = { status: string; user: string; reason: string };
export const lib = (() => {
    const opened: { query: Uint8Array; onItem: (item: { block: number; pending: boolean; followed: boolean; answer: Uint8Array }) => void; onEnd?: (error?: string) => void; stopped: boolean }[] = [];
    const stateHandlers = new Set<(state: { status: string; user: string; reason: string }) => void>();
    const sessionHandlers = new Set<(state: { status: string; user: string; reason: string }) => void>();
    return { opened, stateHandlers, sessionHandlers, state: { status: "live", user: "alice", reason: "" } };
})();

const page = {
    account: { links: { signIn: () => "https://x/sign-in" } },
    // (The page in Home: the test says whether it is framed there, and hears what it asks of Home.)
    onlyInHome: () => inHome.leaving,
    dock: {
        get framed() {
            return inHome.framed;
        },
        round: (want: string) => void inHome.asked.push(`round ${want}`),
        onRoute: (handler: (path: string) => void) => void (inHome.route = handler),
    },
    clientPlugin: () => ({
        state: () => ({ status: "live", user: "alice1", reason: "" }),
        onState: (handler: (state: unknown) => void) => {
            handler({ status: "live", user: "alice1", reason: "" });
            return () => {};
        },
        onSession: () => () => {},
        onPresent: () => () => {},
        networkName: async () => ({ name: "psinet" }),
        // (The plugin's live queries, as the node's library hands them on: the test answers them, with the bytes the plugin answers.)
        live: (query: Uint8Array, onItem: (item: unknown) => void) => {
            const one = { query, onItem, stopped: false };
            inHome.opened.push(one);
            return () => void (one.stopped = true);
        },
        call: async (method: string, args: unknown) => void inHome.called.push(`${method} ${JSON.stringify(args)}`),
    }),
};

const streams = {
    clientPlugin: () => ({
        state: () => lib.state,
        onState: (handler: (state: State) => void) => {
            lib.stateHandlers.add(handler);
            handler(lib.state);
            return () => void lib.stateHandlers.delete(handler);
        },
        onSession: (handler: (state: State) => void) => {
            lib.sessionHandlers.add(handler);
            return () => void lib.sessionHandlers.delete(handler);
        },
        live: (query: Uint8Array, onItem: (item: LiveItem) => void, onEnd?: (error?: string) => void) => {
            const one = { query, onItem, onEnd, stopped: false };
            lib.opened.push(one);
            return () => void (one.stopped = true);
        },
    }),
};

export const { account, dock, onlyInHome } = page;
// plugin-live caches its client. Keep the object stable across suites and
// switch its methods before each test so individual cases can run alone.
const instance: Record<string, unknown> = {};
function install(methods: object) {
    for (const key of Object.keys(instance)) delete instance[key];
    Object.assign(instance, methods);
}
export function usePage() { install(page.clientPlugin()); }
export function useStreams() { install(streams.clientPlugin()); }
export const clientPlugin = () => instance;
