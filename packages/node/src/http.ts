import { WalandError } from "./errors.js";
import {
  DEFAULT_BASE_URL,
  type WalandApiErrorBody,
  type WalandClientOptions,
} from "./types.js";

/** Must match package.json. `sdks:release` checks it. */
export const SDK_VERSION = "0.4.0";

export interface HttpRequest {
  method: "GET" | "POST" | "DELETE";
  /** Path after the base URL, with its segments already encoded. */
  path: string;
  body?: unknown;
  headers?: Record<string, string>;
}

/** Shared by `WalandClient` and `WalandManager`. Not exported from the package. */
export class HttpClient {
  private readonly apiKey: string;
  private readonly baseUrl: string;
  private readonly timeoutMs: number;

  constructor(apiKey: string, options: WalandClientOptions) {
    this.apiKey = apiKey.trim();
    this.baseUrl = (options.baseUrl ?? DEFAULT_BASE_URL).replace(/\/$/, "");
    this.timeoutMs = options.timeoutMs ?? 30_000;
  }

  async request<T>({ method, path, body, headers }: HttpRequest): Promise<T> {
    const controller = new AbortController();
    const timeout = setTimeout(() => controller.abort(), this.timeoutMs);

    let response: Response;
    try {
      response = await fetch(`${this.baseUrl}${path}`, {
        method,
        headers: {
          Authorization: `Bearer ${this.apiKey}`,
          Accept: "application/json",
          "User-Agent": `waland-node/${SDK_VERSION}`,
          ...(body === undefined ? {} : { "Content-Type": "application/json" }),
          ...headers,
        },
        body: body === undefined ? undefined : JSON.stringify(body),
        signal: controller.signal,
      });
    } catch (error) {
      if (error instanceof Error && error.name === "AbortError") {
        throw new WalandError({
          statusCode: 408,
          message: `Request timed out after ${this.timeoutMs}ms`,
          error: "Request Timeout",
        });
      }
      throw error;
    } finally {
      clearTimeout(timeout);
    }

    const payload = await parseJsonBody(response);

    if (!response.ok) {
      throw new WalandError(normalizeErrorBody(response.status, payload));
    }

    return payload as T;
  }
}

/** `/v1/sessions/{sessionId}`, the prefix of every session endpoint. */
export function sessionPath(sessionId: string): string {
  return `/v1/sessions/${encodeURIComponent(sessionId.trim())}`;
}

async function parseJsonBody(response: Response): Promise<unknown> {
  const text = await response.text();
  if (!text) {
    return {};
  }
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return {
      statusCode: response.status,
      message: text,
      error: response.statusText || "Error",
    };
  }
}

function normalizeErrorBody(
  status: number,
  payload: unknown,
): WalandApiErrorBody {
  if (payload && typeof payload === "object" && "statusCode" in payload) {
    const body = payload as WalandApiErrorBody;
    return {
      statusCode: body.statusCode ?? status,
      message: body.message ?? responseStatusMessage(status),
      error: body.error,
    };
  }

  return {
    statusCode: status,
    message:
      typeof payload === "object" &&
      payload !== null &&
      "message" in payload &&
      typeof (payload as { message: unknown }).message === "string"
        ? (payload as { message: string }).message
        : responseStatusMessage(status),
    error: "Error",
  };
}

function responseStatusMessage(status: number): string {
  return `Request failed with status ${status}`;
}
