---
source-title: Regulation (EU) 2016/679 (GDPR), provisions bearing on software that sends data from a user's device
source-url: https://eur-lex.europa.eu/eli/reg/2016/679/oj
source-maintainer: Publications Office of the European Union
source-version-coverage: "original OJ L 119 English text (CELEX 32016R0679) as served; corrigenda and any later amendment not retrieved"
retrieved: 2026-12-21
license: EU reuse policy, source acknowledged (the EUR-Lex legal notice page did not load; confirm the terms before redistribution)
raw: raw/user-data-transmission-gdpr-2016-679-en-2026-12-21.html (served by https://publications.europa.eu/resource/celex/32016R0679, Accept application/xhtml+xml; EUR-Lex itself returned an empty page)
reliability: official
---

# GDPR and data sent off the user's machine

Paraphrase, not legal advice and not a legal-corpus entry. Quote the raw file for wording,
and check the consolidated text and corrigenda before relying on it.

## Is it personal data
- Art 4(1): anything about an identified or identifiable person, directly or indirectly,
  including by an online identifier or location.
- Recital 30: IP addresses and other online identifiers can leave traces that identify
  people. A request that reaches a server carries an IP address.
- Recital 26: pseudonymised data is still personal; identifiability counts all means
  reasonably likely to be used. Truly anonymous data is outside the Regulation.
- Art 4(2): "processing" expressly includes disclosure by transmission.

## Does it apply
- Art 2(2)(c), recital 18: it does not apply to a person's purely personal or household
  activity. It does apply to those who provide the means for it.
- Art 3: controllers established in the Union; also others offering goods or services
  (paid or free) to people in the Union, or monitoring their behaviour there.
- Art 4(7), (8): controller decides purposes and means; processor acts on its behalf.
  Whether a release host, proxy or third-party API is processor, separate controller or
  neither needs a legal assessment.

## Duties that shape a feature
- Art 5(1): lawful, fair, transparent; specified purpose; data minimisation; accuracy;
  storage limitation; security. 5(2): be able to demonstrate it.
- Art 6(1): a legal basis is required: consent, contract, legal obligation, vital
  interests, public task, or legitimate interests (weighed against the person's rights).
  Recital 49 names strictly necessary network and information security as a legitimate
  interest.
- Art 12: information must be concise, intelligible, easy to reach, in plain language.
- Art 13 (collected from the person), given at collection: controller identity and contact,
  DPO if any, purposes and legal basis, the legitimate interest if used, recipients, third
  country transfers and their safeguard, retention, rights including objection and
  complaint, withdrawal of consent where relied on, whether provision is required, any
  automated decisions. Art 14 covers data got from elsewhere.
- Art 25: build in data protection, and by default process only what each purpose needs
  (amount, extent, retention, accessibility).
- Art 28: a processor needs a binding contract with the listed terms; no sub-processor
  without authorisation.
- Art 32: security appropriate to risk, including encryption and pseudonymisation as
  appropriate.

## Outside the EU
- Art 44: transfers to third countries only under Chapter V.
- Art 45 adequacy decision; else Art 46 safeguards (for example standard contractual
  clauses); else the narrow Art 49 derogations (for example explicit informed consent).

## Not covered
ePrivacy Directive rules on access to a user's device, national laws (including non-EU
ones that may apply to users or the maintainer), EDPB guidance and case law were not
retrieved.
