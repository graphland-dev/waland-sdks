package dev.waland;

/** A place on the map. {@code name} and {@code address} may be null. */
public record MessageLocation(double latitude, double longitude, String name, String address) {
  public MessageLocation(double latitude, double longitude) {
    this(latitude, longitude, null, null);
  }
}
