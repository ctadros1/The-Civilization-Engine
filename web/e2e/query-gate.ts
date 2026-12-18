// Between a page and its civ-host, for browser tests of what a panel shows while a read is on its
// way and once it failed (plan §1 rule 2, §7's usable bar: empty, loading and error states). The
// page's socket goes through Playwright: frames pass as they are, except queries of the kinds a
// test names, which are held unanswered or answered with an error frame as the host would send one.
// Nothing reaches the host that the page did not send, and the host's frames reach the page as sent.

import type { Page, WebSocketRoute } from "@playwright/test";
import * as flatbuffers from "flatbuffers";

import * as W from "../src/schema/generated/tce/wire.js";
import { FrameKind, TCE_SCHEMA, decode, encode, type FrameMeta } from "../src/wire/envelope.js";

/** What becomes of a query of one kind: sent on, held unanswered, or answered with an error. */
export type GateMode = "pass" | "hold" | "fail";

/** The message of the errors the gate answers with. */
export const GATE_ERROR = "held back by the test";

interface Held {
  kind: W.QueryBody;
  meta: FrameMeta;
  bytes: Buffer;
  page: WebSocketRoute;
  server: WebSocketRoute;
}

/** The kind of query `bytes` is, if it is one. */
function queryKind(bytes: Buffer): { kind: W.QueryBody; meta: FrameMeta } | null {
  let frame;
  try {
    frame = decode(new Uint8Array(bytes));
  } catch {
    return null;
  }
  if (frame.meta.kind !== FrameKind.Query) return null;
  const q = W.Query.getRootAsQuery(new flatbuffers.ByteBuffer(frame.payload));
  return { kind: q.bodyType(), meta: frame.meta };
}

/** An error frame answering the query of `meta`, as civ-host's are (code `internal`). */
function errorFrame(meta: FrameMeta): Buffer {
  const b = new flatbuffers.Builder(64);
  const message = b.createString(GATE_ERROR);
  b.finish(W.ErrorInfo.createErrorInfo(b, W.ErrorCode.Internal, message));
  const bytes = encode(
    {
      kind: FrameKind.Error,
      schema: TCE_SCHEMA,
      epoch: meta.epoch,
      sequence: 0n,
      correlation: meta.correlation,
      simTime: 0n,
    },
    b.asUint8Array(),
  );
  return Buffer.from(bytes);
}

export class QueryGate {
  private readonly modes = new Map<W.QueryBody, GateMode>();
  private held: Held[] = [];
  private readonly seen = new Map<W.QueryBody, number>();

  private constructor() {}

  /** Puts a gate on `page`'s socket to the host; every query passes until a mode is set. */
  static async on(page: Page): Promise<QueryGate> {
    const gate = new QueryGate();
    await page.routeWebSocket(/\/ws(\?|$)/, (pageSide) => {
      const server = pageSide.connectToServer();
      pageSide.onMessage((message) => {
        const bytes = typeof message === "string" ? Buffer.from(message) : message;
        const query = queryKind(bytes);
        if (!query) {
          server.send(bytes);
          return;
        }
        gate.seen.set(query.kind, (gate.seen.get(query.kind) ?? 0) + 1);
        const mode = gate.modes.get(query.kind) ?? "pass";
        if (mode === "pass") server.send(bytes);
        else if (mode === "fail") pageSide.send(errorFrame(query.meta));
        else gate.held.push({ kind: query.kind, meta: query.meta, bytes, page: pageSide, server });
      });
    });
    return gate;
  }

  /** Sets what becomes of queries of each kind given from now on; those held stay held. */
  set(mode: GateMode, ...kinds: W.QueryBody[]): void {
    for (const k of kinds) this.modes.set(k, mode);
  }

  /** How many queries of `kind` the page has sent. */
  asked(kind: W.QueryBody): number {
    return this.seen.get(kind) ?? 0;
  }

  /** How many queries of `kind` are held unanswered. */
  holding(kind: W.QueryBody): number {
    return this.held.filter((h) => h.kind === kind).length;
  }

  /** Lets the held queries of each kind given go, sent on to the host or answered with an error. */
  release(as: "pass" | "fail", ...kinds: W.QueryBody[]): void {
    const go = this.held.filter((h) => kinds.includes(h.kind));
    this.held = this.held.filter((h) => !kinds.includes(h.kind));
    for (const h of go) {
      if (as === "pass") h.server.send(h.bytes);
      else h.page.send(errorFrame(h.meta));
    }
  }
}

export { W };
