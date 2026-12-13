# Privacy, consent & retention model (H17; code: trust_privacy.rs)

Complements security redaction/auth (H17xD14/D44) and
product privacy docs with the data lifecycle.

## Rules encoded
- Scene content and project files **never leave the device**
  as telemetry/crash/analytics, regardless of consent.
  Explicit user-initiated sharing is a separate,
  approval-gated path.
- Consent is opt-in, scoped per purpose, default off;
  revocation clears scope immediately. Already-collected
  records then fall under retention, not silent keeping.
- Telemetry/crash/support data must have finite retention
  (ceiling 365 days); sensitive categories may not be
  "anonymize-and-keep" — they delete. Legal holds block
  deletion and are named, never silently skipped.
- Minimization: content fields, purpose drift and
  optional-but-collected fields are all violations.
- Data-subject export/delete is *planned* over known records
  (legal holds named in the plan); execution wiring is
  fix-phase.
- Privacy-impact scoring: content leaving the device is a
  hard block, not a score; off-device without opt-in,
  indefinite retention, third parties and multi-purpose
  collection each add risk and a required mitigation.
