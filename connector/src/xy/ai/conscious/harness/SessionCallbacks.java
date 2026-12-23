package xy.ai.conscious.harness;

import java.util.List;
import java.util.ArrayList;
import java.nio.file.Path;
import xy.ai.conscious.model.StatusStats;

/**
 * Connector callback set invoked by {@link SessionProcessor}, in document
 * order, while turning session text into connector-native message objects
 * {@code M}. Only {@link #message(Role, String)} is mandatory; every other
 * callback falls back to it (rendered as plain text via
 * {@link SessionRenderer}) unless a connector overrides it - which is exactly
 * what happens for a message type a connector does not implement, or when
 * {@link SessionProcessor} itself is disabled.
 */
public interface SessionCallbacks<M> {

  /**
   * Plain text turn: normal user input or ordinary agent text.
   */
  M message(Role role, String text);

  /**
   * Reports an untyped path include before its contents are processed.
   */
  default void restoreCache(Path source) {
  }

  /**
   * Reports a parsed result in traversal order, including results in included sessions.
   */
  default void resultLine(StatusStats status) {
  }

  /**
   * A list of reasoning text entries (typically one) together with opaque,
   * connector-specific metadata required to replay them byte-exact; each entry
   * corresponds to a {@link SessionRenderer#reasoningPlaceholder(int)} occurring
   * exactly once in {@code meta}. A connector without such a schema may ignore
   * {@code meta} and fall back to {@link #reasoning(Role, String)}.
   */
  default M reasoning(Role role, List<String> texts, String meta) {
    return message(role, SessionRenderer.reasoning(texts, "{}"));
  }

  /**
   * A tool invocation, freshly requested or replayed from a previous turn.
   */
  default M toolCall(ToolCall call) {
    return message(Role.Agent, SessionRenderer.toolCall(call));
  }

  /**
   * The result of executing a {@link ToolCall}.
   */
  default M toolResult(ToolResult result) {
    return message(Role.User, SessionRenderer.toolResult(result));
  }

  /**
   * Content included from a file, not a result of a provider tool call.
   */
  default M includedFile(ToolResult result) {
    return toolResult(result);
  }

  /**
   * Base for provider callbacks that replay a complete session.
   */
  abstract class Request<M> implements SessionCallbacks<M> {
    private List<String> openCalls = new ArrayList<>();

    @Override
    public final M toolCall(ToolCall call) {
      if (call.id != null && !call.id.isBlank())
        openCalls.add(call.id);
      return renderToolCall(call);
    }

    @Override
    public final M toolResult(ToolResult result) {
      if (!openCalls.remove(result.id))
        throw new IllegalStateException("Tool result without matching call: " + (result.id == null || result.id.isBlank() ? "<missing id>" : result.id));
      return renderToolResult(result);
    }

    @Override
    public final M includedFile(ToolResult result) {
      return message(Role.User, SessionRenderer.toolResult(result));
    }

    protected M renderToolCall(ToolCall call) {
      return SessionCallbacks.super.toolCall(call);
    }

    protected M renderToolResult(ToolResult result) {
      return SessionCallbacks.super.toolResult(result);
    }

    public void assertFullfilledTool() {
      if (!openCalls.isEmpty())
        throw new IllegalStateException("Calls without results: " + openCalls);
    }
  }
}
