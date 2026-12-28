package dev.waland;

/** The API answered with an error, or did not answer in time (408). */
public final class WalandException extends RuntimeException {
  private static final long serialVersionUID = 1L;

  private final int statusCode;
  private final String error;
  private final String body;

  WalandException(int statusCode, String message, String error, String body, Throwable cause) {
    super(message, cause);
    this.statusCode = statusCode;
    this.error = error;
    this.body = body;
  }

  public int statusCode() {
    return statusCode;
  }

  /** May be null. */
  public String error() {
    return error;
  }

  /** The response as the API sent it. */
  public String body() {
    return body;
  }
}
