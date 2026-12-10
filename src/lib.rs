#![forbid(unsafe_code)]
//! The Foreign Intelligence Surveillance Act of 1978, 50 U.S.C. chapter 36,
//! in the titles that do not lapse: electronic surveillance (Title I),
//! physical searches (Title III), and pen registers and trap and trace
//! devices (Title IV) (ADR-0072, amendment 2026-12-09).
//!
//! An order of the Foreign Intelligence Surveillance Court directs a
//! provider of a wire or electronic communication service, a landlord, a
//! custodian or any other person to furnish all information, facilities
//! and technical assistance the surveillance (§ 1805(c)(2)(B)), the
//! physical search (§ 1824(c)(2)(B)) or the pen register (§ 1842(d)(2)(B)(i)
//! and (C)) needs, in secrecy. Unlike section 702, which lapsed on
//! 2026-06-12 and is the regulation `FISA 702`, these titles carry no
//! sunset; once 702's last directives expire, individual orders under them
//! are how the United States reaches what such a person holds.
//!
//! Section 215, 50 U.S.C. § 1861, survives only for investigations begun
//! before 2020-03-15, and is left out. Its duties fall on whoever an order
//! names, never on the installation; what the Quest probes is the
//! installation's exposure, through xmip-core-report-exposure's four exposure
//! requirements, each cited here, and the wire.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// FISA's Titles I, III and IV.
#[derive(Clone, Copy, Debug)]
pub struct Fisa;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "50 U.S.C. § 1824(c)(2)(B)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "50 U.S.C. § 1805(c)(2)(B) and § 1824(c)(2)(B)",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "50 U.S.C. § 1805(c)(2)(B); § 1842(d)(2)(B)(i) and (C)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "50 U.S.C. § 1805(c)(2)(B)",
    },
    &EncryptionInTransit {
        citation: "50 U.S.C. § 1805(c)(2)(B); § 1801(f)",
    },
];

impl Regulation for Fisa {
    fn name(&self) -> &'static str {
        "FISA"
    }

    fn title(&self) -> &'static str {
        "The Foreign Intelligence Surveillance Act of 1978, 50 U.S.C. chapter 36: electronic \
         surveillance (Title I), physical searches (Title III), and pen registers and trap and \
         trace devices (Title IV)"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
