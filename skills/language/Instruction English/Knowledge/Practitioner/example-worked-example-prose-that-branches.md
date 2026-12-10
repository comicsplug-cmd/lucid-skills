---
type: knowledge
kind: example
url: https://owl.purdue.edu/owl/general_writing/the_writing_process/index.html
---

# Worked example: prose that branches

Before:

```
When uploading, if the file is over the limit, but only after compression,
you should reject it, unless it is an image, in which case resize it first.
```

After:

```
Compress the file.
If the file is an image, resize it.
If the compressed file exceeds the limit, reject it.
Otherwise, upload it.
```

A branch written as prose hides the order. When steps branch, write the table:

```
| is image | over limit after compress | action |
| yes      | yes                       | resize |
| yes      | no                        | upload |
| no       | yes                       | reject |
| no       | no                        | upload |
```

One instruction per sentence, imperative, condition before action.

<https://owl.purdue.edu/owl/general_writing/the_writing_process/index.html>

Cited by [Instruction English](../../Instruction English.md).
