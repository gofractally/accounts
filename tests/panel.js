// The sample panel runs directly in the test frame. Compiling this function
// with the suite avoids evaluating strings under the browser's script policy.
export function startPanel() {
    var say = function () { parent.postMessage(Math.ceil(document.body.getBoundingClientRect().height), "*"); };
    addEventListener("load", say);
    addEventListener("resize", say);
    var each = function (root, selector, work) { Array.prototype.forEach.call(root.querySelectorAll(selector), work); };
    each(document, "[data-key]", function (key) {
        var open = key.querySelector(".format"), menu = key.querySelector(".menu"), confirm = key.querySelector(".confirm");
        var show = function (what) {
            menu.hidden = what !== "menu";
            confirm.hidden = what !== "confirm";
            open.setAttribute("aria-expanded", String(what === "menu"));
            say();
        };
        open.addEventListener("click", function () { show(menu.hidden ? "menu" : ""); });
        each(menu, "[role=option]", function (option) {
            option.addEventListener("click", function () {
                // The current one is the current one: choosing it changes nothing.
                if (option.getAttribute("aria-selected") === "true") return show("");
                confirm.setAttribute("data-to", option.getAttribute("data-format"));
                confirm.querySelector(".to").textContent = option.getAttribute("data-name");
                show("confirm");
            });
        });
        confirm.querySelector(".no").addEventListener("click", function () { show(""); });
        confirm.querySelector(".go").addEventListener("click", function () {
            var to = confirm.getAttribute("data-to");
            each(menu, "[role=option]", function (option) {
                var now = option.getAttribute("data-format") === to;
                option.setAttribute("aria-selected", String(now));
                if (now) {
                    key.setAttribute("data-format", to);
                    key.querySelector(".value").textContent = option.getAttribute("data-name");
                    key.querySelector(".from").textContent = option.getAttribute("data-name");
                    // A new format is a new key: its public key is another.
                    key.querySelector(".fingerprint").textContent = option.getAttribute("data-fingerprint");
                }
            });
            show("");
        });
    });
    each(document, "details", function (details) { details.addEventListener("toggle", say); });
    say();
}
