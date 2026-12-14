console.log("I'm in the worker")
importScripts("egglog_demo.js");

let logbuffer = [];
function log(level, str) {
    logbuffer.push([level, str]);
}

const ready = wasm_bindgen("egglog_demo_bg.wasm");
self.onmessage = async event => {
    const { program, proofs, runId, check, checkId } = event.data;
    try {
        await ready;
        if (check !== undefined) {
            self.postMessage({ checkId, requiresProofs: wasm_bindgen.requires_proofs(check) });
            return;
        }
        // Waiting runs resume in order. Keep each run and its log capture synchronous.
        logbuffer = [];
        const result = wasm_bindgen.run_program(program, proofs);
        console.log("Got result from worker", result);
        // Can't send the result directly, since it contains a reference to the
        // wasm memory. Instead, we send the dot and text separately.
        self.postMessage({ dot: result.dot, text: result.text, log: logbuffer, json: result.json, omitted: result.omitted, proofs: result.proofs, runId });
    } catch (error) {
        console.log(error);
        if (check !== undefined) {
            return;
        }
        self.postMessage({ dot: "", text: "Something panicked! Check the console logs...", log: logbuffer, json: "{}", proofs, runId });
    }
};
