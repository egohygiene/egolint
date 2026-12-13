// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT
// Opt-in local-only handshake; no production build asset is generated.
export function egolintReadiness() {
    const configure = (server) => {
        const nonce = process.env.EGOLINT_WEB_RUN_NONCE;
        if (!nonce) return;
        server.middlewares.use("/.well-known/egolint", (_request, response) => {
            response.setHeader("Content-Type", "application/json");
            response.end(JSON.stringify({ egolint_run_nonce: nonce }));
        });
    };
    return {
        name: "egolint-local-readiness",
        configureServer: configure,
        configurePreviewServer: configure,
    };
}
