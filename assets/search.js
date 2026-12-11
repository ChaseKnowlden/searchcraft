const input = document.querySelector("#query");
const clear = document.querySelector(".clear");
const list = document.querySelector("#suggestions");

if (input && clear && list) {
    const form = input.form;
    let timer;
    let request;
    let active = -1;
    let composing = false;

    input.setAttribute("role", "combobox");
    input.setAttribute("aria-autocomplete", "list");
    input.setAttribute("aria-controls", list.id);
    input.setAttribute("aria-expanded", "false");

    function close() {
        window.clearTimeout(timer);
        timer = undefined;
        request?.abort();
        request = undefined;
        active = -1;
        list.hidden = true;
        list.replaceChildren();
        input.setAttribute("aria-expanded", "false");
        input.removeAttribute("aria-activedescendant");
    }

    function updateInput() {
        clear.hidden = input.value === "";
        input.setCustomValidity(
            input.value && !input.value.trim() ? "Enter a search term." : ""
        );
    }

    function select(option) {
        input.value = option.textContent;
        close();
        updateInput();
        input.focus();
        form.requestSubmit();
    }

    function render(titles, prefix) {
        // Match the same word boundaries used by the server, with the final word as a prefix.
        const words = prefix.match(/[\p{L}\p{N}]+/gu);
        const matchPrefix = new RegExp(
            `(?:^|[^\\p{L}\\p{N}])(${words.join("[^\\p{L}\\p{N}]+")})`, "iu"
        );

        for (const [index, title] of titles.entries()) {
            const option = document.createElement("li");
            option.id = `search-suggestion-${index}`;
            option.setAttribute("role", "option");
            option.setAttribute("aria-selected", "false");

            const match = matchPrefix.exec(title);
            if (match) {
                const start = match.index + match[0].length - match[1].length;
                const end = start + match[1].length;
                const highlight = document.createElement("strong");
                highlight.textContent = title.slice(start, end);
                option.append(title.slice(0, start), highlight, title.slice(end));
            } else {
                option.textContent = title;
            }

            // Keep focus on the combobox until the option's click commits the search.
            option.addEventListener("pointerdown", (event) => event.preventDefault());
            option.addEventListener("click", () => select(option));
            list.append(option);
        }

        list.hidden = titles.length === 0;
        input.setAttribute("aria-expanded", String(!list.hidden));
    }

    function schedule() {
        close();
        updateInput();
        const value = input.value;
        const prefix = value.trim();
        if (composing || document.activeElement !== input || prefix.includes('"')
            || (prefix.match(/[\p{L}\p{N}]/gu)?.length ?? 0) < 2
            || [...prefix].length > 80) {
            return;
        }

        timer = window.setTimeout(async () => {
            timer = undefined;
            const controller = new AbortController();
            request = controller;
            try {
                const response = await fetch(`/suggest?${new URLSearchParams({ q: prefix })}`, {
                    signal: controller.signal,
                });
                if (!response.ok) return;
                const titles = await response.json();
                if (request === controller && input.value === value && document.activeElement === input) {
                    render(titles, prefix);
                }
            } catch {
                // Search remains available when suggestions are interrupted or unavailable.
            } finally {
                if (request === controller) request = undefined;
            }
        }, 150);
    }

    input.addEventListener("input", (event) => {
        if (!event.isComposing) schedule();
    });
    input.addEventListener("compositionstart", () => {
        composing = true;
        close();
    });
    input.addEventListener("compositionend", () => {
        composing = false;
        schedule();
    });
    input.addEventListener("blur", close);
    form.addEventListener("submit", close);

    input.addEventListener("keydown", (event) => {
        if (composing || event.isComposing || event.keyCode === 229) return;
        if (event.key === "Escape" && (!list.hidden || request || timer !== undefined)) {
            event.preventDefault();
            close();
            return;
        }
        if (list.hidden || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;

        if (event.key === "Enter" && active !== -1) {
            event.preventDefault();
            select(list.children[active]);
        } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
            event.preventDefault();
            const count = list.children.length;
            list.children[active]?.setAttribute("aria-selected", "false");
            const direction = event.key === "ArrowDown" ? 1 : -1;
            active = active === -1 && direction < 0
                ? count - 1
                : (active + direction + count) % count;
            const option = list.children[active];
            option.setAttribute("aria-selected", "true");
            input.setAttribute("aria-activedescendant", option.id);
            option.scrollIntoView({ block: "nearest" });
        }
    });

    window.addEventListener("pageshow", (event) => {
        if (event.persisted) {
            input.value = input.defaultValue;
        }
        close();
        updateInput();
    });
    clear.addEventListener("click", () => {
        input.value = "";
        close();
        updateInput();
        input.focus();
    });

    input.classList.add("has-clear");
    updateInput();
}
