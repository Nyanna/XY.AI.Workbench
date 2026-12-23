package xy.ai.conscious.connector.google;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.util.stream.Collectors;
import java.util.stream.Stream;

/** Media route documented by Gemini but not included in the generated Batch client. */
final class GeminiBatchDownload {
  private GeminiBatchDownload() {
  }

  static String readJsonl(HttpClient client, String apiKey, String fileName) {
    // Only send the key to Gemini, and accept a resource name, not a URL.
    if (!fileName.matches("files/[A-Za-z0-9_-]+"))
      throw new IllegalArgumentException("Invalid Gemini result file resource name");
    URI uri = URI.create(GeminiConnector.BASE_URL + "/download/v1beta/" + fileName + ":download?alt=media");
    HttpRequest req = HttpRequest.newBuilder(uri).header("x-goog-api-key", apiKey).GET().build();
    try {
      var response = client.send(req, HttpResponse.BodyHandlers.ofLines());
      try (Stream<String> lines = response.body()) {
        if (response.statusCode() != 200)
          throw new IllegalStateException("Gemini result download returned HTTP " + response.statusCode());
        // IAIBatch also exposes the downloaded JSONL for export.
        return lines.collect(Collectors.joining("\n"));
      }
    } catch (IOException | UncheckedIOException e) {
      throw new IllegalStateException("Could not read Gemini Batch result file", e);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
      throw new IllegalStateException("Gemini Batch result download interrupted", e);
    }
  }
}
