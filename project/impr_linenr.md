Der Ruler für das Rendern der Zeilennummern ist recht praktikabel. Ich will ihn ausbauen.

Ich möchte, das eine weitere Metrik gerendert wird: die geschätzte Tokenanzahl
Die geschätzte Tokenanzahl ist der Byteoffset geteilt durch den Faktor 1,25 geteilt ebenso um 1000. Ausgegeben wird ebenso nur alle 1000 Token.
Im Ergebnis sollen so zwei Metriken alle 1000 Einheiten eine Zahl rendern. Überlappen beide hat die Tokenmetrik Priorität.

`/home/user/xyan/xy.ai.workbench/src/xy/ai/workbench/editor/intern/OffsetRulerColumn.java`

[include](/home/user/xyan/xy.ai.workbench/project/index.md)