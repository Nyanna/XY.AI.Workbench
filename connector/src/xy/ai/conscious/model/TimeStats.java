package xy.ai.conscious.model;

import java.util.function.Supplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.StringJoiner;

public class TimeStats {
	/** Epoch millis of the last prompt */
	public long startAt;
	public long endAt;
	/** Runtime of the last prompt in ms, excluding control client time */
	public long durationMs;
	/** Cumulative durationMs of all prompts in the session */
	public long totalMs;
	public long ioMs;
	public long controlMs;
	public long sent;
	public long received;

	private static final Pattern PATTERN = Pattern.compile(
        "\\b(start|end|time|total|io|control|sent|recv):\\s*(-?\\d+)\\b");

	public void start() {
		startAt = System.currentTimeMillis();
	}

	/** Ends the measurement; control time is excluded from the duration. */
	public void stop() {
		endAt = System.currentTimeMillis();
		durationMs = Math.max(0, endAt - startAt - controlMs);
	}

	public <T> T control(Supplier<T> call) {
		long t = System.nanoTime();
		try {
			return call.get();
		} finally {
			controlMs += (System.nanoTime() - t) / 1_000_000;
		}
	}

	public <T> T io(Supplier<T> call) {
		long t = System.nanoTime();
		try {
			return call.get();
		} finally {
			ioMs += (System.nanoTime() - t) / 1_000_000;
		}
	}

	@Override
	public String toString() {
		return String.format(
				"TimeStats [startAt=%s, endAt=%s, durationMs=%s, totalMs=%s, ioMs=%s, controlMs=%s, sent=%s, received=%s]",
				startAt, endAt, durationMs, totalMs, ioMs, controlMs, sent, received);
	}

	public String print() {
	    StringJoiner fields = new StringJoiner(", ");
	    addNonZero(fields, "start", startAt);
	    addNonZero(fields, "end", endAt);
	    addNonZero(fields, "time", durationMs);
	    fields.add("total: " + totalMs);
	    addNonZero(fields, "io", ioMs);
	    addNonZero(fields, "control", controlMs);
	    addNonZero(fields, "sent", sent);
	    addNonZero(fields, "recv", received);
	    return fields.toString();
	}
	
	private static void addNonZero(StringJoiner fields, String name, long value) {
	    if (value != 0) {
	        fields.add(name + ": " + value);
	    }
	}

	public static TimeStats fromString(String s) {
	    if (s == null) {
	        return null;
	    }

	    Matcher matcher = PATTERN.matcher(s);
	    if (!matcher.find()) {
	        return null;
	    }

	    TimeStats stats = new TimeStats();
	    do {
	        long value = Long.parseLong(matcher.group(2));
	        switch (matcher.group(1)) {
	            case "start":
	                stats.startAt = value;
	                break;
	            case "end":
	                stats.endAt = value;
	                break;
	            case "time":
	                stats.durationMs = value;
	                break;
	            case "total":
	                stats.totalMs = value;
	                break;
	            case "io":
	                stats.ioMs = value;
	                break;
	            case "control":
	                stats.controlMs = value;
	                break;
	            case "sent":
	                stats.sent = value;
	                break;
	            case "recv":
	                stats.received = value;
	                break;
	        }
	    } while (matcher.find());

	    return stats;
	}

	/** Accumulates a finished prompt into this (session) total. */
	public void add(TimeStats t) {
		startAt = t.startAt;
		endAt = t.endAt;
		durationMs = t.durationMs;
		totalMs += t.durationMs;
		ioMs += t.ioMs;
		controlMs += t.controlMs;
		sent += t.sent;
		received += t.received;
	}
}
