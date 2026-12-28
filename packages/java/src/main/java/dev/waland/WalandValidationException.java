package dev.waland;

/** An argument is wrong. Nothing was sent. */
public final class WalandValidationException extends IllegalArgumentException {
  private static final long serialVersionUID = 1L;

  WalandValidationException(String message) {
    super(message);
  }
}
