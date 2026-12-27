import { clientPlugin } from "@psibase/common-lib";
import { plugin as accounts, watchRequests, watchPageRequests } from "./plugin-live";
import { presentRequest } from "./request-review";
import { type PublishedReview, presentPublication } from "./publication";

type Methods = {
    publication: { args: { id: string }; result: PublishedReview };
    answer_publication: { args: { id: string; allow: boolean }; result: null };
};
const root = document.getElementById("review");
const params = new URLSearchParams(location.search);
const id = params.get("request");
if (root && id && /^[0-9a-f]{32}$/.test(id)) {
    presentRequest(root, id, params.get("user"), {
        watchRequests,
        watchPageRequests,
        onSession: (stop) => accounts().onSession(stop),
        decide: async (user, key, allow, always) => void (await accounts().callAs(user, "answer_request", { id: key, allow, always })),
    });
} else if (root) {
    const plugin = clientPlugin<Methods, Record<string, never>>();
    void presentPublication(root, location.search, {
        load: (id) => plugin.call("publication", { id }),
        decide: async (user, id, allow) => void (await plugin.callAs(user, "answer_publication", { id, allow })),
        onSession: (stop) => plugin.onSession(stop),
    });
}
