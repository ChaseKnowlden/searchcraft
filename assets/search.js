const input = document.querySelector("#query");
const clear = document.querySelector(".clear");

if (input && clear) {
    const update = () => {
        clear.hidden = input.value === "";
        input.setCustomValidity(
            input.value && !input.value.trim() ? "Enter a search term." : ""
        );
    };

    input.addEventListener("input", update);
    window.addEventListener("pageshow", (event) => {
        if (event.persisted) {
            input.value = input.defaultValue;
        }
        update();
    });
    clear.addEventListener("click", () => {
        input.value = "";
        update();
        input.focus();
    });

    input.classList.add("has-clear");
    update();
}
