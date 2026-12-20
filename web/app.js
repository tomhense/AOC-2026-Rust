import init, { default_input, run_day } from "./pkg/aoc_2025_rust.js";

const daySelect = document.querySelector("#day");
const input = document.querySelector("#input");
const output = document.querySelector("#output");
const runButton = document.querySelector("#run");
const status = document.querySelector("#status");

function loadDayInput() {
	input.value = default_input(Number(daySelect.value));
	output.textContent = "";
}

daySelect.addEventListener("change", loadDayInput);
runButton.addEventListener("click", () => {
	try {
		output.textContent = run_day(Number(daySelect.value), input.value);
		status.textContent = "Finished.";
	} catch (error) {
		output.textContent = String(error);
		status.textContent = "The solver stopped with an error.";
	}
});

try {
	await init();
	loadDayInput();
	runButton.disabled = false;
	runButton.textContent = "Run";
	status.textContent = "WebAssembly ready.";
} catch (error) {
	runButton.textContent = "WebAssembly failed to load";
	status.textContent = String(error);
}
