# Security policy

## Supported versions

Stellwerk is released continuously from `main`. Fixes go into the next release; only the
[latest release](https://github.com/Speicherstadt/stellwerk/releases/latest) gets them. Update the
server and the agents to it.

## Reporting a vulnerability

How to report a problem depends on how severe it is. Please never open a public issue.

- **Report severe problems privately:**
  [Security → Report a vulnerability](https://github.com/Speicherstadt/stellwerk/security/advisories/new).
  Severe means: the problem is exploitable without signing in; exposes, changes or deletes other
  people's data; exposes secrets or grants permissions you don't have; runs an attacker's code
  (including in someone else's browser); or redirects money. A finished fix with a test helps most,
  for example as a patch in the report.
- **For everything else, please send the fix:** an ordinary pull request with a test and the fix.
  Title and description state the new behaviour, not how the attack works.
- **Not sure, or can't fix it yourself?** Report it privately and we'll work out how to proceed.

The maintainer answers in the report; once a fix is released, the advisory is published with credit, if you
want it.

What Stellwerk protects and what it trusts is described in
[Security](https://speicherstadt.org/stellwerk/security.html).
