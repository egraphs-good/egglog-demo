console.log("I'm in the worker")
importScripts("egglog_demo.js");

let logbuffer = [];
function log(level, str) {
    logbuffer.push([level, str]);
}

const ready = wasm_bindgen("egglog_demo_bg.wasm");
// The page renders proofs with this module (see showProofs in index.html).
ready.then(() => self.postMessage({ viewer: wasm_bindgen.proof_viewer_js() }));
self.onmessage = async event => {
    const { program, proofs, runId } = event.data;
    try {
        await ready;
        // Waiting runs resume in order. Keep each run and its log capture synchronous.
        logbuffer = [];
        const result = wasm_bindgen.run_program(program, proofs);
        console.log("Got result from worker", result);
        // Can't send the result directly, since it contains a reference to the
        // wasm memory. Instead, we send the dot and text separately.
        self.postMessage({ dot: result.dot, text: result.text, log: logbuffer, json: result.json, omitted: result.omitted, proofs, proofTexts: result.proofs, program, runId });
    } catch (error) {
        console.log(error);
        self.postMessage({ dot: "", text: "Something panicked! Check the console logs...", log: logbuffer, json: "{}", proofs, proofTexts: [], runId });
    }
};
