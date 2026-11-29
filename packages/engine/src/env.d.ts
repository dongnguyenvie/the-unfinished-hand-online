// Build-time variables the engine reads; the web app's Vite build replaces them (apps/web/src/vite-env.d.ts).
interface ImportMetaEnv {
  /** `1` builds the debug kit in (docs/debug-kit.md): here, the network faults of `net/net-fault.ts`. */
  readonly VITE_DEBUG_TOOLS?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
