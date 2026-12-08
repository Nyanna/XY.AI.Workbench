package xy.ai.conscious.connector.openai;

import java.io.IOException;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.nio.file.attribute.FileTime;
import java.time.Duration;
import java.time.Instant;
import java.time.OffsetDateTime;
import java.time.format.DateTimeParseException;
import java.util.Comparator;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.regex.Pattern;
import java.util.stream.StreamSupport;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;

/**
 * Resolves the bearer token for a configured key. Plain API keys are returned
 * unchanged; client ids of the form {@code oaiapp_*} are resolved to the access
 * token stored in {@code ~/.xy.ai.workbench/openai_oauth_<clientId>_*.json}.
 */
public final class OpenAIBearerResolver {
  static final Pattern CLIENT_ID = Pattern.compile("^oaiapp_[A-Za-z0-9]+$");
  static final Duration MAX_IDLE = Duration.ofHours(1);
  private static final String DIR = ".xy.ai.workbench";

  private record Entry(String accessToken, Instant expiresAt, Instant lastAccess) {
  }

  static final class ExpiredTokenException extends IllegalStateException {
    private static final long serialVersionUID = 1L;

    ExpiredTokenException(String key, Instant expiresAt) {
      super("OpenAI OAuth token for " + key + " expired at " + expiresAt);
    }
  }
  private final Map<String, Entry> cache = new ConcurrentHashMap<>();
  private final ObjectMapper mapper = new ObjectMapper();
  private final Path directory;
  private static final OpenAIBearerResolver SHARED = new OpenAIBearerResolver();

  public static boolean isOAuth(String key) {
    return key != null && CLIENT_ID.matcher(key).matches();
  }

  public static OpenAIBearerResolver shared() {
    return SHARED;
  }

  private OpenAIBearerResolver() {
    this(Paths.get(System.getProperty("user.home"), DIR));
  }

  OpenAIBearerResolver(Path directory) {
    this.directory = directory;
  }

  public String resolve(String key) {
    return resolve(key, false);
  }

  private String resolve(String key, boolean reload) {
    if (!isOAuth(key))
      return key;
    Instant now = Instant.now();
    Entry cached = reload ? null : cache.get(key);
    if (cached != null && Duration.between(cached.lastAccess, now).compareTo(MAX_IDLE) > 0) {
      cache.remove(key, cached);
      cached = null;
    }
    if (cached == null || !now.isBefore(cached.expiresAt)) {
      cached = load(key);
      if (!now.isBefore(cached.expiresAt))
        throw new ExpiredTokenException(key, cached.expiresAt);
    }
    Entry updated = new Entry(cached.accessToken, cached.expiresAt, now);
    cache.put(key, updated);
    return updated.accessToken;
  }

  String reload(String key) {
    return resolve(key, true);
  }

  private Entry load(String clientId) {
    Path file = findFile(clientId);
    try {
      JsonNode json = mapper.readTree(file.toFile());
      String token = json.path("access_token").asText("");
      if (token.isEmpty())
        throw new IllegalStateException("No access_token in " + file.getFileName());
      String savedAt = json.path("saved_at").asText("");
      if (savedAt.isEmpty() || !json.path("expires_in").canConvertToLong())
        throw new IllegalStateException("Missing saved_at/expires_in in " + file.getFileName());
      Instant expiresAt = OffsetDateTime.parse(savedAt).toInstant().plusSeconds(json.path("expires_in").asLong());
      return new Entry(token, expiresAt, Instant.now());
    } catch (IOException | DateTimeParseException e) {
      throw new IllegalStateException("Cannot read OpenAI OAuth file " + file.getFileName() + ": " + e.getMessage(), e);
    }
  }

  private Path findFile(String clientId) {
    try (DirectoryStream<Path> files = Files.newDirectoryStream(directory, "openai_oauth_" + clientId + "_*.json")) {
      return StreamSupport.stream(files.spliterator(), false).max(Comparator.comparing(this::modified)).orElseThrow(() -> new IllegalStateException("No OpenAI OAuth file for " + clientId + " in " + directory));
    } catch (IOException e) {
      throw new IllegalStateException("Cannot access " + directory + ": " + e.getMessage(), e);
    }
  }

  private FileTime modified(Path p) {
    try {
      return Files.getLastModifiedTime(p);
    } catch (IOException e) {
      return FileTime.fromMillis(0);
    }
  }
}
