---
type: knowledge
kind: practitioner
url: https://cheatsheetseries.owasp.org/cheatsheets/HTML5_Security_Cheat_Sheet.html
---

# OWASP: HTML5 Security Cheat Sheet

Do not insert untrusted data as markup; use textContent instead of innerHTML.

<https://cheatsheetseries.owasp.org/cheatsheets/HTML5_Security_Cheat_Sheet.html>

## Locator

> To assign the data value to an element, instead of using a insecure method like element.innerHTML=data; , use the safer option: element.textContent=data;
> — OWASP HTML5 Security Cheat Sheet, Web Messaging

> Compare event.origin exactly against the full origin(s) you expect
> — OWASP HTML5 Security Cheat Sheet, Web Messaging

Cited by [Client Security](../../Client Security.md).
