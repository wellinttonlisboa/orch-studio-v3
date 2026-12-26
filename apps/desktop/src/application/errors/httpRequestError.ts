export type HttpErrorBody = {
  error?: string;
  code?: string;
  /** Name the message refers to, such as a server or a provider. */
  subject?: string;
};

export class HttpRequestError extends Error {
  readonly status: number;
  readonly body: HttpErrorBody | null;

  constructor(message: string, status: number, body: HttpErrorBody | null) {
    super(message);
    this.name = "HttpRequestError";
    this.status = status;
    this.body = body;
  }

  serverMessage(): string | null {
    const text = this.body?.error?.trim();
    return text && text.length > 0 ? text : null;
  }
}
