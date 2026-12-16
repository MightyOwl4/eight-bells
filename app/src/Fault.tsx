import { Component, type ErrorInfo, type ReactNode, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

/** Written to `eight-bells.log`, so a fault can be read after the window is gone. */
export function note(what: string) {
  invoke("fault", { what: what.slice(0, 4000) }).catch(() => {});
}

/** Puts what runs and the end of the log on the clipboard, to be pasted into a report. */
export async function copyReport(): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(await invoke<string>("report_of_faults"));
    return true;
  } catch {
    return false;
  }
}

/** The button that copies the report, and says that it did. */
export function CopyReport() {
  const [said, setSaid] = useState("");
  return (
    <>
      <button className="plain" onClick={() => copyReport().then((ok) => setSaid(ok ? "Copied: paste it where you report it." : "It could not be copied: the file is eight-bells.log."))}>
        Copy a report
      </button>
      {said && <span className="dim"> {said}</span>}
    </>
  );
}

/** A fault in drawing a screen is said, on the screen and in the log, in place of an empty window. */
export default class Fault extends Component<{ children: ReactNode }, { fault: string | null }> {
  state = { fault: null as string | null };

  static getDerivedStateFromError(error: unknown) {
    return { fault: error instanceof Error ? `${error.name}: ${error.message}` : String(error) };
  }

  componentDidCatch(error: unknown, info: ErrorInfo) {
    note(`the window: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}\n${info.componentStack ?? ""}`);
  }

  render() {
    if (this.state.fault === null) return this.props.children;
    return (
      <div className="fault">
        <h2>This screen could not be drawn</h2>
        <p>{this.state.fault}</p>
        <p className="dim">It is written in eight-bells.log, beside your limits. The bells are not affected: they do not need the window.</p>
        <button className="main" onClick={() => this.setState({ fault: null })}>
          Try again
        </button>{" "}
        <CopyReport />
      </div>
    );
  }
}
