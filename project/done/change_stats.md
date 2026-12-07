Baue Parsing und Ausgabe(Print) der TokenStats um. Das einzige Pflichtfeld ist "total" (nur im Print). Alle anderen Felder sollen nur ausgegeben wedren wenn ihr Wert von 0 abweicht.


```java
package xy.ai.conscious.model;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class TokenStats {
	public long inputToken;
	public long outputToken;
	public long reasoningToken;
	public long totalToken;
	public long cacheRead;
	public long cacheCreate;

	@Override
	public String toString() {
		return String.format(
				"TokenStats [inputToken=%s, outputToken=%s, reasoningToken=%s, totalInToken=%s, cacheRead=%s, cacheCreate=%s]",
				inputToken, outputToken, reasoningToken, totalToken, cacheRead, cacheCreate);
	}

	private static final Pattern PATTERN = Pattern
			.compile("total: (\\d+), in: (\\d+), out: (\\d+), reason: (\\d+), read: (\\d+), write: (\\d+)");

	public String print() {
		return String.format("total: %s, in: %s, out: %s, reason: %s, read: %s, write: %s", totalToken, inputToken,
				outputToken, reasoningToken, cacheRead, cacheCreate);
	}

	/**
	 * Parses stats previously produced by {@link #print()}, or {@code null} when
	 * {@code s} does not contain such a fragment.
	 */
	public static TokenStats fromString(String s) {
		if (s == null)
			return null;
		Matcher m = PATTERN.matcher(s);
		if (!m.find())
			return null;
		TokenStats stats = new TokenStats();
		stats.totalToken = Long.parseLong(m.group(1));
		stats.inputToken = Long.parseLong(m.group(2));
		stats.outputToken = Long.parseLong(m.group(3));
		stats.reasoningToken = Long.parseLong(m.group(4));
		stats.cacheRead = Long.parseLong(m.group(5));
		stats.cacheCreate = Long.parseLong(m.group(6));
		return stats;
	}

	public void add(TokenStats stats) {
		inputToken += stats.inputToken;
		outputToken += stats.outputToken;
		reasoningToken += stats.reasoningToken;
		totalToken += stats.totalToken;
		cacheRead += stats.cacheRead;
		cacheCreate += stats.cacheCreate;
	}
}


```
Result Stats: id=96238111, total: 1568, in: 590, out: 978, reason: 265, read: 0, write: 0, start: 0, end: 0, time: 0, total: 0, io: 0, control: 0, sent: 0, recv: 0
Thinking:
**Refining fragment parsing**
Thinking:
**Implementing fragment parsing**
Thinking Meta: {"type":"reasoning","id":"rs_0abeaca259abf15f016b16bc8cc18c87d2a5d28b88bb8ff31f","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"},{"type":"summary_text","text":"{{reasoning-text-1}}"}],"content":[],"encrypted_content":"gAAAAABrFryXh-G6huaqomqffz-YAagSimWJfL8GQsRrUzX9-X5Nxoik2nDMhXFmnYm1Arr30FfwT1xYF-3r_RiDe1sIue6zmBcuumEognWSmXhGeKhzhIif6M3evO2whWUH1nH4lMV_4aV5MEfFxPwpDN0PFMugeu0rGretTR6OtdfQZRNVvkAsvRvMuXOLclJz873jXraidrITM1wbBn3-dIKubAYkrjBbfIVTMiGGtTyFxUze_GkpKh_EDJD87_td5QxqQjul0wg7stzlXp9aCib1BZ8d_-MF43AUJGfekozaCfZg2Q8IDVtabcjgGr6Xoc-u3QxWQoSO62S_be_xV0gDoX1EGvOJru16NJUNlRkFXtmA9xT3lmLfhgFM_A2XZXPsinAJ2EtTvNOE05yOAeRUrzwniikPXwmh0vFywcqUM1PxGDix2vswLL1YFjOAqcLHRYfVkFEj9JzKb7G7LXQTIa9R8DMcKXU8hgLxcI3cUlCaROIQilbxtWzK3GQSb1R5geTyJibfoFEwnLYVkdsHFBiQkmn80t1FRhBiVE813oaa6sEbog_ZKVegIcDaRWLZJu3S5SuU72rbB4wdlh2HZonNekMtegKUS_uMphDLJUKHapd_et0xI4fsHn0w-Jkux12HgLWxHLfqHeQCmWNXJOfuDVeDZ0rItn6nJ9JqZv20h-h5ZOlEy6OrvBgwdZlCK-pHio4sMNsZEt0UcgUoc-f59GqLeDcNcHVfJrhLShHBT4nLlXlJuRNkSiG3lDgEPuG3d7zrA9IcUo4fy8T3IRnxZHrTAsciuLa3NoDvoGzrJkjwKqH9nSuufestldeFpSxRyJ8O4XhDeuv59vdtI0euLwILWMzJQN2gkvunv7PyHSPWyh6TtrABkwnhR4OgDiRUaxc9CgjIWWSB460TqAywLrNi_aorKi_h-U3DiFyIC7uT1uxios1ZDwvDTmAwsDtU0Q2msfsiM0kuL292uNYfpkZ9wUS96b-RIHCCj3azJbTfk_IINMv3VznoJxdpa5vjz36LFz0tMsGiA5mmGYVxBNFeS4_aOIxkImKlqRw15giyX6xz1yr2CarMBy-bPHQzI_9jTJWbn9frLN2wl4r_ReSaKEFjPKqLwHbeGfAp8Vn2sgwWJiRDToY1aGTNQp1-kf7jtyHbaCuLo75Kh2-m_80X80UZlEYqwT2K5FS9d3kkYsSSv02_DIxQ0xTkl3cJMJu-oV01o1QEU3SQNiqv1zLUcAhXXNJRk46w0UofbK0DLrvLBz_z14KNHetkz16VUHiQ2QnkA6kQg0CdQEdr4WAjCJ8dqbxcVxUUSVmdsQ1jd8WTj7omYbutGQ_xQleNPtdlIJEfviUSsOhdhl4JZFSORkt0bdF39zMXQj03yTeOBJVfSVEeVT23Tq4TzHLW9RLOwTJP8mCZbGX7OcnPW4l94crfFszIAPKkIOT3lQcWCzTStC1Zz-x7kbzgvMOsasRBgVNyErjQwCB6608ODYhFQ8nNueeZjxg1pWvt-UWnjizjy-BKmE7YVo55UYFdDCcl4GNXJY8PVw7SAcmNlZsAAL8suEGowu7Xvlr1inNaCB_2AtjH2t8kjcne2XSvvz6LSIzi371wuKmCyfMMI3askmOWDgiJX4cUkyEJ9Q93WR_Ku1VryzVfMNXsnfBeZMORQfx5TFrWlfpUiXK7-8yy0osaqj_SEp3YZDH9wvU9DtcJszg3bCcSvDBJY-nWQjEG2VUpkYOE8AZGPJSaW4F4dEnPjZ9CTsXUOH-h18RQBg5fZLM2EpEOsqG-EhsdUsMj6PMOU2w96cXxzrLUyp6rijN9Z1hShbnm-8OPEPSnr4RdGeFC3BmEdQTCHw68nHvJhcXJIBr_D5FN9zkwGvlkivWjOJPrC5VDP0RrCEnCh-8jLJxhi0j2lMoBSnn0SDXTSDRg53baLgRJTEU1STKiHrt0FOcuWbyJ9o-Q1M_1jG6aTOi4zc5xv-V6o1h0LSPPt7Bkksv6mDreBEafMgnNT-qDdeGEF2MuTzJoRtxrRgi7KczL0ZCHEdBZi5fJWKQABa0Qddu1NfICT7nTgrDzkINlT0BSDgeuvBbKnNDCEGPAZh3GIAOKcKaJHiN2W3rdY4BP-2Yw5YlOv1rk4XWI6oL3Wjm9qP6xyhPnfGuDXu0qMw5mi2Mwjwc4zBuncs33ArHag2G1NqadDkHcV5BHjU5PipSUsYrjqWdbeVwiy5oYdntE6ng2MHLD1iFGsRo7hQ0KBkvPvhfLr-29YI7LTWWYm2QcCFhLGKFHVKdtDl1IRSlEXy3DNBI5xuut84FwwxLxZqx0lNyJQfRo5tsPDsdH9_mqvHnN8eOfhHYpDxVeeodHWw_4UzqwPg8BvhuR6x2xqJyAQPZTMJzlUd8NwVDu7q6hasdw1cM-8BULWUJI2dt5Aetb6EeUSZ9Xf8nQ3KWfWDpiZbdxnYntSacdZYHDlh5kgQLN2teTn-qJIGOqDul2K-l3qtLsv8PVbF4JZOKBGXjTB7uaYFq7hkkPQUyKrl3DxcqX8nWlHYA0h7inGY9KHetplxr6mU7infraUs81HdxCwwLBEfYGs7tRL8tauwPfRR3s4VeohLrUPeIONJdXTm-6N9NcYE1plYHCfD3BHRrMmTCj6H7GZDU594JKGSt09XdBCiTHCfHHRUOL39j871shAuiCA3tt2E5tYdqP2lbyh0tsQRmWoXkB4o7-SST_gYEB_zUePyt6WKwVYrtt-7w_42-u12XZrLyVeZuGeiWvHL-H3TLzH_eTly6d4n_E6Ol1luR9m6UYTghuT8ggE1UbHMSJkOM1hnodJccHPkwAMOLNik24Uhb42SxdhGolQPfN-cPSmtsLgoaZbzAwHYxiU5586HBTChsJUquXv4vq_QH9uoHQcPwuJ4reZcDZBG3A-RHVWw7cQ4BSX3kMv3ZV_H5PTYh7iZP5j8FT7q6FlpvzZTP0J18CaFpWEhLXmPaeUC_TC8O9QBfTj1Ih0LflNa0R1EjOpzHvo-o7S_88Ueq2HnIYRaWbpDKG81XXjdf5Ala6gxknMxqyrgUNkH1W7W9OAGuzewJwxBKyG-Sj8nAowjIOoNFoBqXVSsfp0XBQpyfwiKZgWFp_OUv9yDJyTSJs3eY8apRCbIjSL5ksKMVeKAYZgIOCWZN6PI_KWMsxTF7CurDIWTtrPVFMyjW3irXj38r9aDrEqOS5CKvQ6PL8X41RYNmzPuq0ls2E4wh32IsDo9pC-QZ2PLhWo3lcosFzXy0I6jukjVGyfXSQo2RnW5NyVcCWu6bhKREwC6M6jsTylKO-SD61vxlCamB0hWHlxh0UpuHFTxqEZC6ZWrW-tNGHp9WOWfx_j9WDLCFpilobXV-k8DaUVFdJHip-5GVIszyxTOXqWcM8gxafiqAvcBgW7LrcFlg6BFxII3JUp1cqKnRyMEaZDn87FGewYbA7m-LbENXG0Osqpxwm7cxFkTmbEZurlum1Y7EdUZaH8xA2wCK3Rck4TxZJ-vErtSk2QREAMUQclFVGNfUuphG5mmlpOBGr36w-UxJvpT0X4BAD1fmD1bI0p8h-5ChCXLDR5EqC7BLZLAji71wj7khZzwyQiwrzkGorgWlm4nk6EpQpTIkfE6CIiha8i22BIkyXoRgqHAVLvrISj40bon6Jk8XXY3tpfRSpCBTOu_YXJyljua5EnH247uHDy8Kpaen0GSZ6xvDZbo3j5tzGDwId8Rgo8Jx9RNEqwbbnR6zpSLkJ6_ae78E3XiXQfdlx2nsZX5kJK3FHd4LGtojqJsYOVD4I9pOmQOFk8Xb139lWOvyMfgu1wnbEzU1BqNy6_UDXei9SLPDln7LuGYa6x8lCtZRFN2i2Q7fCarMHmZwXbRPasPIxbX7n6QqRSTeUg_MBdpXmWs0uQXCQbX9YkuFVsFSHaXJvvxWFd7EEV_UhNaan0N6zEBT3ZF8TcM364j74cdtOd0R6E29FVsSgaExucXRQrHvh37eaRB6R7EA6PLys0oE0zoJNzjUZGRJ2hRRbKBqfChusVVkzoMM-LJP8ZsUlmJjfzJLZuHt2InwA7ZepnVcpxHRQbW1HPTpMIhcBolMvAJWn6g6W0Hr_Ar01UFFGGwJ_QVRDxAYLQ5tsJH2112ETYmBcnKoVyn254RTHPZ6LSNpPXBsJNGhN9RJKylJOsyXMyWg3Ad3y7th_4tbv5Y3Koi7615-Bvc8fIJCjoU2fXBipHJtiFeoiGxUUJKpSABK-NZ3pFT_bz_GKL1D-8JaSiejwy5IkYb0pKCYNUJsMjzbrt-4O4l8Z8LJZrKBIJ-TJKHApgE43hmg6LstFe_AlTAHUm6nBUSgefb0lNcc5GYfH_X-r0rqn_sokt3M1l3zparl_fvMPuf89YOikRpzQCmxOMXX-UjBZtMlowtjUFPArklIBPhabOHr0_I2Hz_uP9Qi9fto7nmrYDd680kRW8yBSxeK6hTVQS5ZwZ5lakJ7ZDvEQ8BA7QG1t3yq906Ylp3YcVEeYY4v3C8AvmjBgNQArIhGdTm6yiiHbpCeKtR3FonEjtw0O_9Sg_QjXLf1qGXQZWvlq1c6Fri-qTUXLA8rK9P1TJOlqvj78ZSfQAv3w-t5SVDWmLd6WIAaQkKvZhm4hNTzZ6zC5uD3zU1bBX_uBvghJMjfniGFmM5ooxN9Vhx_7h2pF5lyXs8484rk3guRLybGXi8r3JLHn3XFtqyiGFJPABY_p9YuMo4jbNZkISB9MZ7iyP5lbUTWlH9E_gxhvgp8gxGuCSmKZNbyPx9PpKeMOoD2q-wxcgaXTwJETBx6xnXeWwO2BwypM0HLk13cHGcibIio5bmOH67gOHbRLU7sLCLWHh6HN-yFqIIxGaiO2N0ITvwEwINbv1-Iq5PF1Hz9tQ0TMSuYoEg0SGDSXeyREWZiqBZ5fAwZxAF8ErgjSARzLKrw8ZASsqieqYlPlcqynuLdo2mCXfnCBx59YweIEJka-oFSkGqSU_qvcc8AroNQ5DQ1G5ZslA-cYivXg7ZXXmGuMstG2KAmvdYAuGzgpgq5lVOBjn3qDNgk8FETyHOvPHVqHoL_gXrqLqXJF94tKh2I54sH3rDndsS1ngdJ82qCxx6iK9QmPZGPPxTmUw2DB5_XtC37tT9Wx6S9xhvf3sXBQhgFPcw3pC1SREvdg1YH55zTrobCfPfmA7Pjf689gu04YOzOoe1EB7Pt-y3_hVh_R0oRQFy-lDamGYAc3qBFmf_n2zvlcpn3CYOKkzsGZq2IxUh-GlLN4y3KUnMvd0HFEzUlgnSR544nG0Thh3PIE3hUWyTCeN9hC4rt2aOniNQk0K7b2_dMbhaXKUqERbOarnwfK1nnFACB18k7DRV6ds0so0dy3hr_guwMGEdutCaXVfE2mg6hQ0XRTC0cejvlNbV_IKaad1usUdc8cLgz_zHeoLNkyYBsUptLQsTMw_puWdsOEUh8iU4XJgunzqT26pDDlKr54IDIZr-YzTDHgWq6w2w46vtukg2TV6CfekbveTgbGTwhSpp1naOs4OxmDBtI7wf-T7Tr_vNE-A8Jflq3WgOtf5tqMG10cVKsbl3ivvmnfQ8AcurUjqEE9DDxFS0D3fM-xuTOci4L2xr0pMxDEdqNnkTRvny0x2Yf7qGxFbCUvCutw8QbR_17ISeWazYyOOFkmOhcAY2Q6v0Os3HoA1kn4cmLzpp5Ohe59krcIhmsitm1DqqmhXaIcwQYbP0uKabPB7k-SNnanv8bPispWsddMMGzyc6_tNh2E0vuIrSXrLzOWHS2Ln4Seevhk1aWP0GAJPYrg1DVWGnyYw5CddICrH3MAMZtSrnWYd0LVcwC7yISzcOXh1z3nfM32MdcCd9zQ-K5jCOaFEsVV2bmvgG1D1Nwq3RqdMfuu-1Cm8r0II7SIRdpUvBa3QuBWxxd0l3X5j26gB-5uBY-9GhZpxprR4ui4_mw8K0QFWRt0MNmPCqItW3TGdURfTocIErj-rnDeYijlX1bq4ieoD16fV3u5pZAkisbG7dV-HGxVWyTs5QMW50RECH19VndTvb1ymrDExLRJj1UtvkD4daoQsyuKEmczHjnRR3F7mTjyeza58knEj6sqhLOAEeoNYLPHAvJxzAkuargFGTkB_Pmpl7av"}
`print()` gibt `total` immer aus, alle anderen Felder nur bei Werten ungleich `0`. Beim Parsen sind sämtliche Felder optional und ihre Reihenfolge ist beliebig. Fehlende Werte bleiben `0`; ohne erkanntes Feld wird `null` zurückgegeben.

```java
package xy.ai.conscious.model;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class TokenStats {
	public long inputToken;
	public long outputToken;
	public long reasoningToken;
	public long totalToken;
	public long cacheRead;
	public long cacheCreate;

	private static final Pattern PATTERN = Pattern.compile(
			"\\b(total|in|out|reason|read|write)\\s*:\\s*(-?\\d+)\\b");

	@Override
	public String toString() {
		return String.format(
				"TokenStats [inputToken=%s, outputToken=%s, reasoningToken=%s, totalToken=%s, cacheRead=%s, cacheCreate=%s]",
				inputToken, outputToken, reasoningToken, totalToken, cacheRead, cacheCreate);
	}

	public String print() {
		StringBuilder result = new StringBuilder("total: ").append(totalToken);
		appendNonZero(result, "in", inputToken);
		appendNonZero(result, "out", outputToken);
		appendNonZero(result, "reason", reasoningToken);
		appendNonZero(result, "read", cacheRead);
		appendNonZero(result, "write", cacheCreate);
		return result.toString();
	}

	private static void appendNonZero(StringBuilder result, String name, long value) {
		if (value != 0) {
			result.append(", ").append(name).append(": ").append(value);
		}
	}

	public static TokenStats fromString(String s) {
		if (s == null) {
			return null;
		}

		Matcher matcher = PATTERN.matcher(s);
		TokenStats stats = null;

		while (matcher.find()) {
			if (stats == null) {
				stats = new TokenStats();
			}

			long value = Long.parseLong(matcher.group(2));
			switch (matcher.group(1)) {
			case "total":
				stats.totalToken = value;
				break;
			case "in":
				stats.inputToken = value;
				break;
			case "out":
				stats.outputToken = value;
				break;
			case "reason":
				stats.reasoningToken = value;
				break;
			case "read":
				stats.cacheRead = value;
				break;
			case "write":
				stats.cacheCreate = value;
				break;
			}
		}

		return stats;
	}

	public void add(TokenStats stats) {
		inputToken += stats.inputToken;
		outputToken += stats.outputToken;
		reasoningToken += stats.reasoningToken;
		totalToken += stats.totalToken;
		cacheRead += stats.cacheRead;
		cacheCreate += stats.cacheCreate;
	}
}
```

Beispiele:
- Alle Werte `0` → `total: 0`
- `totalToken = 15`, `inputToken = 10`, `outputToken = 5` → `total: 15, in: 10, out: 5`
- `fromString("out: 5, in: 10")` → `outputToken = 5`, `inputToken = 10`, alle anderen Werte `0`

Baue Parsing und Ausgabe(Print) der TimeStats um. Das einzige Pflichtfeld ist "total" (nur im Print). Alle anderen Felder sollen nur ausgegeben werden wenn ihr Wert von 0 abweicht.

```java
package xy.ai.conscious.model;

import java.util.function.Supplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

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
			"start: (\\d+), end: (\\d+), time: (\\d+), total: (\\d+), io: (\\d+), control: (\\d+), sent: (\\d+), recv: (\\d+)");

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
		return String.format("start: %s, end: %s, time: %s, total: %s, io: %s, control: %s, sent: %s, recv: %s", startAt,
				endAt, durationMs, totalMs, ioMs, controlMs, sent, received);
	}

	public static TimeStats fromString(String s) {
		if (s == null)
			return null;
		Matcher m = PATTERN.matcher(s);
		if (!m.find())
			return null;
		TimeStats t = new TimeStats();
		t.startAt = Long.parseLong(m.group(1));
		t.endAt = Long.parseLong(m.group(2));
		t.durationMs = Long.parseLong(m.group(3));
		t.totalMs = Long.parseLong(m.group(4));
		t.ioMs = Long.parseLong(m.group(5));
		t.controlMs = Long.parseLong(m.group(6));
		t.sent = Long.parseLong(m.group(7));
		t.received = Long.parseLong(m.group(8));
		return t;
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
```
Result Stats: id=1236554619, total: 1734, in: 878, out: 856, reason: 275, read: 0, write: 0, start: 0, end: 0, time: 0, total: 0, io: 0, control: 0, sent: 0, recv: 0
Thinking:
**Ich bereite Parser-Ersetzungen vor.**
Thinking:
**Ich bereite StringJoiner-Ersetzungen vor.**
Thinking Meta: {"type":"reasoning","id":"rs_032566bd7fb164f3016b16bd22f99487d2adfbb78e393f534e","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"},{"type":"summary_text","text":"{{reasoning-text-1}}"}],"content":[],"encrypted_content":"gAAAAABrFr0w1I8HBRXXlCslCt1cURUwFyGYzxZJXvwdWy2AC_5R0laCaqkSFCauMA6AmAcSBgOEpiNKLfMOtSz84-OFn2mZSb48EjA2FaccmtyeAI2_LX_DmrL1Y3NQaE-8A0aSBdMlaK1eWKeHTNiLAOZBNjOc3sg3Svbltp5xBasp23dbjP6ih669C2jqqRcxZBhdyEeoMgpvm1BD61kdYI3ALAlXiQbriK_dUO8jtd2DXOInSf694EHfpiIL-pzjlw2lc2dmbVG8fUbgbMYeLw4Zs-lsBDaDarl1coJdqzMjETlpgi2ee2IL24hVhXm9CiEJEkM1aQPI9zCXibzTtwqEUKnDQiMRafIs5VJg_sQcEdFEJ85Ty-0E4mJ-eJJBBkZP76Xp4m9USu_VImq1UDIntf1yCcLMFY62KajPS7RWf6ATQxvGTkbfOB-mp3dAVnSeKJ2_rwzpMCV2dZVQmpja4y0euzalTNIbxv2OOi_uyqgbKTsoeHghfF11rLzTMnuJi7PsbDcQQjn_bQ9daN2LZdwPZ1Iink3j-DU61St59k9_rEW1OVIFxnduXr_ykC6ldk766eoJxuieV62Owj8AoM0vZR-XGLmJFpcnBV40fI5q9UqveXHVKW6K_ucJpEf_mF55U2r8ryLFucH2P1wuHCB-aMTrhlzpq8SDrE0m_nne2EGe8uDsVxtw1vpAh4GziaRc2xcG35P-VNbfZrWIkCLAvoGHIWu67pCi7BPG-Eh3QBYDOvDNQgLGHaTFcpWYOprNjIGHTGmRpUMArt9uRiTQolHDJEJHmwjZANDUuxAt424RcwE9RRclW2zArRu1RDHYLmFyous37XM-yjLcJ1RXev-i95cSLmxkRz7GmHKgoLOPdW9joE_zwFhvY9QRX0jKLJTkI-DLJpIhkNVQg59eniVf8Qg2wrpkVvKRz4NgFt0g59i10g_Eds2crt9hRJMFZdCvxDLj7CQMtlsisXkWRuuRWH8KBUVwdTO6UN4POjdO3R9-sC8POODUbPQax28CJEg1z9FqMh7pXyQNiliH2ewtDL-hESGUcZO_kqfVRF0Oi6LBCm1dHZeJpJRM-xu4MEX0jcypKQw_CKe73pdiFIFuSejMcaOEX8YezsYdabZ4bWxuT5zdANHSfj907O12nZwbhuMoH64FwQm-SBrTsrd0T58h-w4SHdt7VKlYjz7rNgcoYc8jNiQvsDQCuIiUuZMIzmGkbYUU-MeEvkGUtbTrV5GnORbbhdmziCRZDkUO0lxQLzWHk9v_0t57cmdaR6gr_eeSBBlDKSM300BINTazA8q6U6xEw9-E_J70NkZ7TWEcBMRla1cy8popN_J1YHowjMTGqpkJd2fWdyuBkLggozbRpkUmF6QU4cRkHc8PkCK7aQ6yBAQZkNnkFISjrvtLaO1-LDYGALD2YI_JUSR8jPtluz43eiNojL0xMK2ZuIFkPQ6UEIw1rlpMDcP_BkzH-I65mdmXUoAenyqsh-_tDxSmDnhW3GrvctMvCgNFFE-dlCC_ABQK9p3FAcW15XHBsbNL3oxwTvXFFgkvaDO5HfbzLIaEcePGmN9g3j2S3o2OEhqYfSPM9MRg1w8jEdL4AVlzK0dKxw_z_1_8Q8YaG0DfpDhmq_I6F5FjO3UEDsvw2FPtz5D1Qf29idG4_uqxlKlTUiDwf1JvjAi-kpnQicAHchXq4Npk97mdvzxFkgOfTcYlwu5H0f8CiQJuXJQoL27eV430nsQKhavCGfnid2R8Hr-Mx7P2YR4Gl5IpDQEoZWQwJEjss7UoP_o0Og2a47XzKnSYEWaLm3Nt_5MARUGt_IpS923XzkXojE1RU-ApCvI85STYEoGq1vNWnBZna2YY0sa0JFKb4_O3ncFZtt4xE8ndoyy9mfvu83q3qgiUzAcdwWX4yAiowfeWgL8shCXJpjj9OUzVlJ9lu2WS9F01jDJOH_1RWtNQce3HJKVbURh4zRx8MzDJVHGB4nRoorJOg1pyVmuBQKD_XzZ9JhWrWEiLNXq-7CR-8zogjj8fXclfp2YEJ0gw4RZ41hMSU9cpJCV7OWiyZxvzzvvbc8AS442ajNQYnWQQA9RyRZ-ORC3xTx3nlV-X2fyrYq6wo4UMS6beEL-T8NIsWjgdj0zCu5q4EVhOB7XTCFI-utnKuDjDNU7DMCtme0Kv6N-Xg2GwHO9zlCzGuVk-Pi4CiTKKhGD9ZQOZ0ERYDFmqH0ceYuHrZ4NX5GiMLU9Vl6lLnG3CoLqviLpvopKUOKrTm9ZbjkaeJ1yAvx0zI4u_wTBSkWyLSM_w1Gw1vNCP8i_X95sPDFkZnnb0Z5M86sozKxk4xn7dnaX8GPRyWhskOHabQrBiHW4Hn1omATUBCY7w43fW5Dlg_tLJz7Yul6QFOeHSKepIhXsTz03eYuOBryEqFuD1luC-97zJVHURvRm5NZ3enxl14qraOs3ntEYzE8MQMdsIftpbBMTRiJhoKt7pToLkvXFKIQK9IwL2PFEjCYRJylVTh_swrJZPJ0ZQ9oCrAbd9xVhMZOIkmH0vtmdLiDBHPeEgEvjo4V6Ffd8FxWdxTgE2VefoW-ixbDsksxhGJnqp67nXlKJ8PM3gZkqYXkfTudIhL__cJS3peKnWGbhSHSlYbMHAJ0YSSAMOHGJDyshAguEHc81Y0MNompp0Jmna5meH-soHR0MlX2x3I7ThWYjldBFVq1-AOIzYJAQm02hLTzJKasuqah_hh6UNbaRNDqGvOKWrIZOesb-oIbyD-eZmCjcbfqeFIFuDNwwY6KeR7B-ZdHRnuQG3ZN1dGmBb_qNziQ4RhYbVPDB6RJOqaRoCrU7WRlQnDw2jTf1QZvuzqdjpw9tJ8nTslDfCJuZk9nvxI8909-K_rvNrbBezAc0g2c8AzsDwm75qj6HeXDIvjuxSUb-FyH971fZkbCfDZGc0bQ8IdHUCVIu6hxFo9CP2iKwJeAdSuwFybOuHwqlQLXGGngCqTaHmLJi-2QsDJHHgqAB1STv7PdCUHmIEypuZKGsfglpwEOlji1UWnt00J1VZRy37Ww2Ho9x_znhYvLLIfXg0wyNzgNGHUzdeH3C2_riMZMPuYjp4xUwcrbWs28n6uwxE4G46ziAt5MUouApDsLMkS1JSMHWPrcqEEQo1nLgPgxryVbDXIThwnna2RTKx9qCivQADPzWXDYNCS6_OT8RLa-4nOz6DtLxjOXqgMDnkx8L6hlJz8QBM1YPUwa5SHTyL-NBVW-jBElXOZIrQg4K1J4RVq_jP1t-4GlEGDjw3LimT0Z5grFjSR1SqKEfvSHj84gcCeArqLU3T95242qFov7d0QnjEY6v9IfkmmN85k_JQaLQpYgIDmfq6Nly30pLwl_HA7ON_NopFZN9kzwarlqtYy8yp6YVwM-A94kD0y0ZnXfyNg4Sy1Bp4M8WjVzVvFn7C0UkJKfxzRYpmSEA-IwXHVegZDnBbT3SC64k8u_ilnsZEzZT2dqwc06ho_WyLXRL9WnWEfPe0Q8ZjQ0ue8VndZ3amooJh-Eq_oq3g6SSVR4sD7QDvOQERPAUYGJ4hMPw41Ah5pFUSSyuj9x_Y7lP-3-prWz-o9CWP8WnjPQYYXPd3_jgaT1gJc6iFWRG2BwbsMhYlMjxlASz9CWw5PxtTQV-PXOuEwXkYU9UR9A__KUf8dVwZVjcSHbSTdtIMYMMlG56i_ycrN2TJNmwfSazLLXbQRnChmi5ADdWiyqja-3YWHY9ATBYFbux79oFRHiBPnC3FfPhuOt2NuDtHjqHe4zRDO4V6KU2j71dsDdmjpbfHwpjsgYpUmlghlhdhqJXgG9aJ4vluj2gzj_GRniA_zyhJrqepK_IEzpBi1q3C9qRZ8X_PvZht30q_KujkaKQiBxlFeae9w--JyXm_CgUR8O3pcB-A9FRGVRLib1yT3fg4Eph_pDJx016h0sP80OYFqa4PX4mweYF7nbb3Eeuo-LxdGS7evQj7uhIBeVZB1T7jgx-H0jL74AxB5Eq9iWORjei-PG83I3v3WxLnywpvLBSOtPTC5214E0LN5CZei1y3KJPnXAq1S9V2EBFFH-CNSGDcVd-obBe04_fCKYk6zPd9oQmq0uVQAEgEEMPMenb7zOjbYwNXRCrXaVX-K2llmS_H6n57bpDXVcoZW3kWYNqS8AWPIL9CvRJbPg477HVPBKexpzcc2JhiHkl2_HOAAHJA2glnCtoCOFohOhDfqySubGJVIFMdzu32zSZMLdkbtB34D1UX1jrYHgslXkKUWOMsdwqW1dG6JI3DgQJPPGyYq_OEIg5z5EObVuXE4SaCYMBDKjR6W08rrBrRahzJgFYznht0c66bzUFKAxvfNYqH4lJPhHykGqabWra3r0cP8VIh03UUsFJMDKONsiSsKteMdbIaVLWdffN8PwVANW3264C4qcfL6ZsS1dc6h8zCsgsdqLPll6YgSrI-6M3MDT3B52dGX1uo61wCz6lwEM5QaD2hsbfKuOmuQVzV-Oz-0t9_z5CuAAyEAmIbLimfZSCtu2OFQkpdQkZl9Rh92udXgLq7_gp-flIxPgAOePfysa1XpC3dixV2m9tIIfwesiCPKlDI1qIRBg1Jn9ZRK_Fv_lpfO6u8YvtKNLKqguihxiCg5bGrHYw63qsnmlTsusYzSfvjZwgpiT_S_r1BysHa8TQIlJVHwcby7Fg_fMMKFsUh-bv1AEa7jsYWyKddBqG0QfuDWu5KiQ61P2SPGxKGmkaNd6kHegit61R_b9VjLJT7zZEWZ7Ze4xr4FzEuRbbzh_1dqK8DLGqaNuqyWw0QI-ZITwLLlbO3Voi9_QpA9iRFP5W-JwVGoQ5iMIwxH3-1pkKncZ43DvUtGTVKe3H8T-KIiA0w8oSI74UGHwRBesbjub8jexO8kRUVUJao6OTfV10Rm9qIknWq4405atHxrxRU_jUwRnc9hz56feOuYMKOswZYJW3mmM3nnLZxOqhJagecO1Xa4fl5tLUKjl4FodZDLTfgPoN7NJHKBsW9LgPNVCb22eqUMZiu6nyU00XQCmpAsWCa_kPHLObCB4sqv-BdLlj6Fqzo5bMzacIkqXH_UnVbJZlmKAdazBEvWeEOplze-zu1ihawZcLHxnOnP0FPO9cw6iGYCYa7-TL979tnOfScAOP5vsZAc0CN2zhC1Qf1uWg3mL7bGn9zhOoGNGtFy1Xfiua1eqdktMkB85_FnUxF2dAJ-fLkG_BeZu9v7KranizVmQ8K1EmPO2iMmMw-owGEjS0wVE5OTE0iK4XtujVNBTp9M9XQo9YW5g1_hTCdCIf7srSHcfgXliUqgQoSffF0aLEmzegHvloOUqENIfQJTYzOO4p-uXQQSuBY0jvS7B64OvtQP68lGNCEh9KtB6TfwaC9XP4Ztehn1KNacH2rpiAX7lo7fqh-CnHam_rtQ4cQ0BlBkig_x-zG270jyQuMLiKVH8TXwYgG_pPbe6JQUWjaswlULaPGEG8tMryQMHj7TqfEMdsd1HS7PDis9u8UJTFxFC0HOrqNz8JD5JYhtO0aFlNuuviG0wp49ENezKJ-WgWkFz0r9Fj2AxLUhiAHdrM_0geM14sy30rZa8x__lHZC00k7Hs78z1TQueyqxbvRfo1m4xP-Dnqz47Mi1v0XQlWTVZTaxMxsfvyo0qNLmbmnsyNm7H95b-pDHsopRNgPqHq0rdwiBlaMVNDK5ttKlWYrWoqD8DDWuH4Y-BLZVvz7haEvS1pI7A3y3PZaMKuy-eekLIv7B1yd6FeU6YjKy2gnueMOIBbdN1u99LXQMDYGO8ecue4Zti4nVX-0MxfgyywIvMIw91B0Migsj2as84d3KMa_7G0wwpKupBulGl719i54FFuai0JcjLdl82OC5z56pwaZHUgd36M5HqC_9oCJSj5cwI8hwjqkHHG8-VKTpTNpDqVTNR2clEn2nAKFRglxD2pGbH4lJyh2MWoGySvH22unUiCK7dFJklVdk_eOqt5Gd4bVjnD1E0LyzWYotAWisDO902aXi5IgAozuxxUKs0FylNc6D4c3WAHujRS6MeTjWG2jlvgCIEZss4MTkanvctBdbiU76DE2QSFYREUnVMoFj8_r2USNZjla2JGASHqEhq0zDMm6I2XKtdCNn37TvTRCtnjjIwBvNtcmw-yEqdlDUa96sgnZ_M1Tb264ZQ_bPTSnSbmIgz-jyGm4OmjI1X2uLo2TcR8CQsq7hLkMvYEE8u8CYRor7vSD_LqEc1vzjQ3GFIYX9HEGIIUzMk-EpyCW20j1sTKq3mdEyfVrknCWx-DUvEa7echSnaL6pDN8dLqO-krzAb2ccGMOUJhjLpBgBAbi1DtqfTR_PRFudN5Nn9-2a00puUwMYV6s6Rdeqo="}
`print()` gibt `total` immer aus, alle anderen Felder nur bei einem Wert ungleich `0`. Beim Parsen sind sämtliche Felder optional und ihre Reihenfolge ist beliebig. Fehlende Felder bleiben `0`; bei `null` oder ohne erkanntes Feld liefert `fromString()` weiterhin `null`.

Ergänze diesen Import:

```java
import java.util.StringJoiner;
```

Ersetze `PATTERN`, `print()` und `fromString()` durch folgende Implementierung inklusive Hilfsmethode. Der Rest der Klasse bleibt unverändert:

```java
private static final Pattern PATTERN = Pattern.compile(
        "\\b(start|end|time|total|io|control|sent|recv):\\s*(-?\\d+)\\b");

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
```

Beispielausgaben:

```text
total: 0
time: 125, total: 500, recv: 42
total: 500, control: 10, sent: 100
```