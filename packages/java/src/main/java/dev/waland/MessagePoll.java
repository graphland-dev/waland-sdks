package dev.waland;

import java.util.List;

/**
 * A question with answers to choose from.
 *
 * @param options 2 to 12 different options
 */
public record MessagePoll(String question, List<String> options, boolean allowMultipleAnswers) {
  public MessagePoll(String question, List<String> options) {
    this(question, options, false);
  }
}
