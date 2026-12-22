/* WHY: Verification of font discovery, mapping, and customization logic. */

use super::*;
use std::fs;
use tempfile::TempDir;

include!("font_definitions_discovery_tests.rs");
include!("font_definitions_mapping_tests.rs");
