---
type: knowledge
kind: practitioner
url: https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html
---

# OWASP: SQL Injection Prevention Cheat Sheet

The sink decides the defence: parameterized queries before any escaping.

<https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html>

## Locator

> Resolution: define the SQL structure separately from its data values, then bind those values through the database API: use parameterized queries for dynamic data values; use fixed application-owned choices for dynamic table names, column names, sort order (ASC, DESC), etc.
> — OWASP SQL Injection Prevention Cheat Sheet

Cited by [Input Validation](../../Input Validation.md).
