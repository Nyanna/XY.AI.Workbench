Autoapprove system beep bei Pass, mit actionbar symbol default aus
Cleanup:
- Methoden nur von tests und nicht im code aufgerufen werden bereinigen

IR-Graph based Coding ideas:
- IR datenbank als graph mit visualisierung
- dependencies Abhängigkeit limitieren: ausgehend begrenzt, eingehend beliebig pro funktion/objekt
- Aggregieren: wenn konstante in methode alleinig verwendet, dann zur Methode/Objekt ausgeben
- IR Graph als server mit live updates und AST rendering