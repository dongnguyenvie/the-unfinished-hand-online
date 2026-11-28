// Build-time variables of the web client (apps/web/.env.example).
interface ImportMetaEnv {
  /** Origin of bins/api, without `/v1`. Unset: `<page protocol>//<page host>:7001`. */
  readonly VITE_API_URL?: string;
  /** `1` builds the debug kit in (`window.__debug`, F9 overlay; docs/debug-kit.md). Never set for a release build. */
  readonly VITE_DEBUG_TOOLS?: string;
}
