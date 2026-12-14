# Disclosure + incident/support runbook (RM-1888, RM-1895, H10/H18)

Written counterpart of `write_h_security::DisclosureCase`
and `write_h_support`. Targets are internal, not promises.
No staffing, forum, on-call rota or SLA commitment is
claimed to exist; naming owners is a maintainer decision.

## Vulnerability disclosure

1. Report privately to the maintainer (channel named in
   the promoted `SECURITY.md`; promotion is integrator
   work outside this slice's file set).
2. Acknowledge within the severity target (critical 1d,
   high 2d, medium 3d, low 5d).
3. Fix within target (7/14/30/60d), disclose with an
   advisory id within 14/30/60/90d, credit the reporter
   unless they decline.
4. `disclosure_overdue` flags missed stages; disclosure
   without an advisory id is a process failure.

## Incident response

States: detected -> triaged -> mitigating -> monitoring
-> resolved -> postmortem -> closed (monitoring may fall
back to mitigating). Every open incident has a named
commander, a stated user impact, and a status update at
the agreed cadence; silence is flagged, not accepted.
Bad releases must record rollback consideration.
Postmortems are blameless, with root cause, ordered
timeline and owned action items. Drills (security,
corruption, outage, bad release) are scheduled and their
actions tracked to closure; a drill never run is reported
as such.

## Support

- Support bundles require consent, redaction and a passed
  secret scan; project files need a separate opt-in.
- The doctor model covers GPU, browser, codec, font and
  asset health; unknown health is never reported as ok,
  and broken checks carry a remedy.
- Ticket first-response targets are internal (blocker 4h,
  major 24h, minor 72h, question 120h); blockers past
  target must escalate. Unsupported-version reports are
  answered plainly as such.
