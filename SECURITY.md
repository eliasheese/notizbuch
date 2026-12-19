# Sicherheit

## Lücken melden
Bitte **nicht** als öffentliches Issue. Nutze auf GitHub unter **Security › Report a vulnerability** („Private Vulnerability Reporting“) eine vertrauliche Meldung. Beschreibe, was möglich ist, wie man es nachstellt und welche Version betroffen ist.
Du bekommst eine Antwort, sobald es geht; Notizbuch wird in der Freizeit gepflegt, feste Fristen gibt es nicht.

## Was geschützt wird
- Alles bleibt lokal; die App überträgt keine Notizen.
- Geschützte Abschnitte und Bibliothekskennwort: PBKDF2-SHA256, AES-256-CBC mit HMAC. Ein vergessenes Kennwort lässt sich nicht zurücksetzen.
- Bekannte Grenzen: Ältere Tagessicherungen können Inhalte unverschlüsselt enthalten (ein Hinweis steht im Dialog). Plugins sind gewöhnliche Programme mit den Rechten des Nutzers und sehen den Klartext entsperrter Seiten. Die App ist nicht notarisiert.

## Unterstützte Versionen
Nur die jeweils neueste Version.
