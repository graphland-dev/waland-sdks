package dev.waland;

/**
 * A contact card.
 *
 * @param phone phone number, e.g. {@code +8801712345678}
 * @param organization may be null
 */
public record MessageContact(String name, String phone, String organization) {
  public MessageContact(String name, String phone) {
    this(name, phone, null);
  }
}
