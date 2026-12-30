import { HttpClient, sessionPath } from "./http.js";
import {
  validateSendMessageParams,
  validateCheckNumberParams,
  assertNonEmpty,
} from "./validate.js";
import type {
  CheckNumberParams,
  CheckNumberResult,
  ReverseOtp,
  SendMessageParams,
  SendMessageResult,
  SendOtpParams,
  SendOtpResult,
  StartReverseOtpParams,
  StartReverseOtpResult,
  WalandClientOptions,
} from "./types.js";

export class WalandClient {
  private readonly sessionId: string;
  private readonly http: HttpClient;

  constructor(
    apiKey: string,
    sessionId: string,
    options: WalandClientOptions = {},
  ) {
    assertNonEmpty(apiKey, "apiKey");
    assertNonEmpty(sessionId, "sessionId");

    this.sessionId = sessionId.trim();
    this.http = new HttpClient(apiKey, options);
  }

  async sendMessage(params: SendMessageParams): Promise<SendMessageResult> {
    validateSendMessageParams(params);

    const body: Record<string, unknown> = {
      chatId: params.chatId.trim(),
    };

    const text = params.text?.trim();
    if (text) {
      body.text = text;
    }
    if (params.mediaUrl?.trim()) {
      body.mediaUrl = params.mediaUrl.trim();
    }
    if (params.mediaFilename?.trim()) {
      body.mediaFilename = params.mediaFilename.trim();
    }
    if (params.location) {
      body.location = params.location;
    }
    if (params.contact) {
      body.contact = params.contact;
    }
    if (params.poll) {
      body.poll = params.poll;
    }
    if (params.replyTo?.trim()) {
      body.replyTo = params.replyTo.trim();
    }

    return this.http.request<SendMessageResult>({
      method: "POST",
      path: `${sessionPath(this.sessionId)}/send`,
      body,
      headers:
        params.idempotencyKey === undefined
          ? undefined
          : { "Idempotency-Key": params.idempotencyKey.trim() },
    });
  }

  /** Send a one-time code that you generated, in a ready-made message. */
  async sendOtp(params: SendOtpParams): Promise<SendOtpResult> {
    const { idempotencyKey, ...otp } = params;
    assertNonEmpty(otp.chatId, "chatId");
    assertNonEmpty(otp.otp, "otp");
    assertNonEmpty(otp.brandIdentifier, "brandIdentifier");
    if (idempotencyKey !== undefined) {
      assertNonEmpty(idempotencyKey, "idempotencyKey");
    }

    return this.http.request<SendOtpResult>({
      method: "POST",
      path: `${sessionPath(this.sessionId)}/send-otp`,
      body: { ...otp, chatId: otp.chatId.trim(), otp: otp.otp.trim() },
      headers:
        idempotencyKey === undefined
          ? undefined
          : { "Idempotency-Key": idempotencyKey.trim() },
    });
  }

  async checkNumber(
    params: CheckNumberParams | string,
  ): Promise<CheckNumberResult> {
    const normalized =
      typeof params === "string" ? { number: params } : { ...params };
    validateCheckNumberParams(normalized);

    return this.http.request<CheckNumberResult>({
      method: "POST",
      path: `${sessionPath(this.sessionId)}/check-whatsapp-number`,
      body: { phone: normalized.number.trim() },
    });
  }

  /** Start a verification that the user completes by sending you a WhatsApp message. */
  async startReverseOtp(
    params: StartReverseOtpParams,
  ): Promise<StartReverseOtpResult> {
    assertNonEmpty(params.brandIdentifier, "brandIdentifier");
    assertNonEmpty(params.expectedPhone, "expectedPhone");

    return this.http.request<StartReverseOtpResult>({
      method: "POST",
      path: `${sessionPath(this.sessionId)}/reverse-otp`,
      body: params,
    });
  }

  /** Get a verification's status. The API allows one check every 2 seconds. */
  async getReverseOtp(id: string): Promise<ReverseOtp> {
    assertNonEmpty(id, "id");

    return this.http.request<ReverseOtp>({
      method: "GET",
      path: `${sessionPath(this.sessionId)}/reverse-otp/${encodeURIComponent(id.trim())}`,
    });
  }
}
