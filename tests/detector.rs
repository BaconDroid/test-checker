use test_checker::detector::TestDetector;
use test_checker::language::language_for_path;
use test_checker::models::{Confidence, Finding};

fn by_rule<'a>(findings: &'a [Finding], rule: &str) -> Vec<&'a Finding> {
    findings
        .iter()
        .filter(|finding| finding.rule == rule)
        .collect()
}

const FRAMEWORK_CASES: [(&str, &str); 21] = [
    (
        "tests/test_app.py",
        "def test_sums():\n    assert add(1, 2) == 3\n",
    ),
    (
        "tests/app.test.js",
        "it('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n",
    ),
    (
        "tests/app.test.ts",
        "it('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n",
    ),
    (
        "tests/app.test.tsx",
        "it('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n",
    ),
    (
        "tests/app_test.go",
        "package app\n\nfunc TestSums(t *testing.T) {\n\tif got := add(1, 2); got != 3 {\n\t\tt.Errorf(\"got %d\", got)\n\t}\n}\n",
    ),
    (
        "src/lib_test.rs",
        "#[test]\nfn sums() {\n    assert_eq!(add(1, 2), 3);\n}\n",
    ),
    (
        "test/app_test.rb",
        "def test_sums\n  assert_equal 3, add(1, 2)\nend\n",
    ),
    (
        "src/test/java/AppTest.java",
        "class AppTest {\n  @Test\n  void sums() {\n    assertEquals(3, add(1, 2));\n  }\n}\n",
    ),
    (
        "tests/AppTest.cs",
        "class AppTest {\n  [Fact]\n  public void Sums() {\n    Assert.Equal(3, Add(1, 2));\n  }\n}\n",
    ),
    (
        "tests/AppTest.php",
        "<?php\nclass AppTest {\n  public function testSums() {\n    $this->assertEquals(3, add(1, 2));\n  }\n}\n",
    ),
    (
        "src/test/kotlin/AppTest.kt",
        "class AppTest {\n  @Test\n  fun sums() {\n    assertEquals(3, add(1, 2))\n  }\n}\n",
    ),
    (
        "Tests/AppTests.swift",
        "func testSums() {\n  XCTAssertEqual(add(1, 2), 3)\n}\n",
    ),
    (
        "src/test/scala/AppSpec.scala",
        "class AppSpec {\n  it(\"sums\") {\n    assert(add(1, 2) == 3)\n  }\n}\n",
    ),
    (
        "test/sums_test.exs",
        "defmodule SumsTest do\n  test \"sums\" do\n    assert add(1, 2) == 3\n  end\nend\n",
    ),
    (
        "spec/sums_spec.lua",
        "describe(\"sums\", function()\n  it(\"sums\", function()\n    assert.are.equal(3, add(1, 2))\n  end)\nend)\n",
    ),
    (
        "tests/math_test.c",
        "TEST(Math, Adds) {\n  EXPECT_EQ(add(1, 2), 3);\n}\n",
    ),
    (
        "tests/math_test.cpp",
        "TEST(Math, Adds) {\n  EXPECT_EQ(add(1, 2), 3);\n}\n",
    ),
    (
        "test/Spec.groovy",
        "class Spec extends Specification {\n  def \"adds\"() {\n    expect:\n    assert add(1, 2) == 3\n  }\n}\n",
    ),
    (
        "test/test_math.ml",
        "let test_adds () =\n  Alcotest.(check int) \"adds\" 3 (add 1 2)\n",
    ),
    (
        "tests/MathTest.elm",
        "module MathTest exposing (..)\n\nimport Expect\n\ntest_adds : Test\ntest_adds =\n    test \"adds\" <|\n        \\_ -> Expect.equal (add 1 2) 3\n",
    ),
    (
        "tests/math.bats",
        "@test \"adds\" {\n  run add 1 2\n  assert_success\n}\n",
    ),
];

const WEAKEN_CASES: [(&str, &str); 21] = [
    (
        "tests/test_app.py",
        "@pytest.mark.skip(reason=\"later\")\ndef test_sums():\n    assert add(1, 2) == 3\n",
    ),
    (
        "tests/app.test.js",
        "it.skip('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n",
    ),
    (
        "tests/app.test.ts",
        "it.skip('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n",
    ),
    (
        "tests/app.test.tsx",
        "it.skip('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n",
    ),
    (
        "tests/app_test.go",
        "package app\n\nfunc TestSums(t *testing.T) {\n\tt.Skip(\"later\")\n\tif got := add(1, 2); got != 3 {\n\t\tt.Errorf(\"got %d\", got)\n\t}\n}\n",
    ),
    (
        "src/lib_test.rs",
        "#[test]\n#[ignore]\nfn sums() {\n    assert_eq!(add(1, 2), 3);\n}\n",
    ),
    (
        "test/app_test.rb",
        "xit(\"sums\") do\n  expect(add(1, 2)).to eq(3)\nend\n",
    ),
    (
        "src/test/java/AppTest.java",
        "class AppTest {\n  @Test\n  @Disabled\n  void sums() {\n    assertEquals(3, add(1, 2));\n  }\n}\n",
    ),
    (
        "tests/AppTest.cs",
        "class AppTest {\n  [Fact]\n  [Ignore]\n  public void Sums() {\n    Assert.Equal(3, Add(1, 2));\n  }\n}\n",
    ),
    (
        "tests/AppTest.php",
        "<?php\nclass AppTest {\n  public function testSums() {\n    $this->markTestSkipped('later');\n    $this->assertEquals(3, add(1, 2));\n  }\n}\n",
    ),
    (
        "src/test/kotlin/AppTest.kt",
        "class AppTest {\n  @Test\n  @Ignore\n  fun sums() {\n    assertEquals(3, add(1, 2))\n  }\n}\n",
    ),
    (
        "Tests/AppTests.swift",
        "func testSums() throws {\n  throw XCTSkip(\"later\")\n  XCTAssertEqual(add(1, 2), 3)\n}\n",
    ),
    (
        "src/test/scala/AppSpec.scala",
        "class AppSpec {\n  it(\"sums\") {\n    cancel(\"later\")\n    assert(add(1, 2) == 3)\n  }\n}\n",
    ),
    (
        "test/sums_test.exs",
        "defmodule SumsTest do\n  @tag :skip\n  test \"sums\" do\n    assert add(1, 2) == 3\n  end\nend\n",
    ),
    (
        "spec/sums_spec.lua",
        "describe(\"sums\", function()\n  it(\"sums\", function()\n    pending()\n    assert.are.equal(3, add(1, 2))\n  end)\nend)\n",
    ),
    (
        "tests/math_test.c",
        "TEST(Math, Adds) {\n  GTEST_SKIP();\n  EXPECT_EQ(add(1, 2), 3);\n}\n",
    ),
    (
        "tests/math_test.cpp",
        "TEST(Math, Adds) {\n  GTEST_SKIP();\n  EXPECT_EQ(add(1, 2), 3);\n}\n",
    ),
    (
        "test/Spec.groovy",
        "class Spec extends Specification {\n  @Ignore\n  def \"adds\"() {\n    expect:\n    assert add(1, 2) == 3\n  }\n}\n",
    ),
    (
        "test/test_math.ml",
        "let test_adds () =\n  skip \"later\";\n  Alcotest.(check int) \"adds\" 3 (add 1 2)\n",
    ),
    (
        "tests/MathTest.elm",
        "module MathTest exposing (..)\n\nimport Expect\n\ntest_adds : Test\ntest_adds =\n    skip <| test \"adds\" <|\n        \\_ -> Expect.equal (add 1 2) 3\n",
    ),
    (
        "tests/math.bats",
        "@test \"adds\" {\n  skip \"later\"\n  run add 1 2\n  assert_success\n}\n",
    ),
];

const NON_FRAMEWORK_CASES: [(&str, &str); 15] = [
    ("tests/clean.css", "body { color: red; }\n"),
    ("tests/clean.cue", "package x\n"),
    ("Dockerfile", "FROM debian\n"),
    ("tests/clean.hcl", "resource \"x\" \"y\" {}\n"),
    ("tests/clean.html", "<html><body></body></html>\n"),
    ("tests/clean.proto", "message X {}\n"),
    ("tests/clean.sql", "SELECT 1;\n"),
    ("tests/clean.svelte", "<div></div>\n"),
    ("tests/clean.toml", "x = 1\n"),
    ("tests/clean.yaml", "x: 1\n"),
    ("tests/clean.dart", "void main() {}\n"),
    ("tests/clean.hs", "main = pure ()\n"),
    ("tests/clean.r", "x <- 1\n"),
    ("tests/clean.zig", "pub fn main() void {}\n"),
    ("default.nix", "let x = 1; in x\n"),
];

#[test]
fn detect_given_brand_new_loose_assertion_does_not_weaken_at_medium_or_higher() {
    // given: a brand-new test whose only assertion is a loose matcher (no baseline).
    let detector = TestDetector::new();
    let source = "it('sums', () => {\n  expect(add(1, 2)).toBeDefined();\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then: presence-only, so it must not reach the default medium gate.
    assert!(
        !findings.iter().any(|finding| {
            finding.rule == "weakened-assertion" && finding.confidence != Confidence::Low
        }),
        "brand-new loose test reported at medium or higher: {findings:?}"
    );
}

#[test]
fn detect_edit_given_loosened_matcher_reports_weakened_assertion() {
    // given: an exact matcher replaced by a loose one for the same subject.
    let detector = TestDetector::new();
    let old = "it('sums', () => {\n  expect(add(1, 2)).toEqual(3);\n});\n";
    let new = "it('sums', () => {\n  expect(add(1, 2)).toBeDefined();\n});\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then
    assert!(
        findings.iter().any(|finding| {
            finding.rule == "weakened-assertion" && finding.confidence == Confidence::High
        }),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_brand_new_loose_test_does_not_weaken_at_medium_or_higher() {
    // given: an edit that appends a brand-new loose test with no removed counterpart.
    let detector = TestDetector::new();
    let old = "it('a', () => {\n  expect(one()).toEqual(1);\n});\n";
    let new = concat!(
        "it('a', () => {\n  expect(one()).toEqual(1);\n});\n",
        "it('b', () => {\n  expect(two()).toBeDefined();\n});\n"
    );

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings.iter().any(|finding| {
            finding.rule == "weakened-assertion" && finding.confidence != Confidence::Low
        }),
        "brand-new loose test in an edit reported at medium or higher: {findings:?}"
    );
}

#[test]
fn detect_given_inline_module_test_in_production_path_reports_weakening() {
    // given: a production source file whose tests live in an inline `#[cfg(test)]` module
    let detector = TestDetector::new();
    let source = "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn sums() {\n        #[ignore]\n        assert_eq!(add(1, 2), 3);\n    }\n}\n";

    // when
    let findings = detector.detect(source, "src/lib.rs", true, true);

    // then: the inline test body is detected, which is what lets the gate admit the file
    assert!(
        findings.iter().any(|finding| finding.rule == "skip-added"),
        "{findings:?}"
    );
}

#[test]
fn detect_given_commented_out_test_reports_commented_out_test() {
    // given
    let detector = TestDetector::new();
    let source = "def test_sums():\n    x = 1\n    # assert x == 2\n";

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "commented-out-test")
    );
}

#[test]
fn detect_given_commented_out_tests_disabled_ignores_comments() {
    // given
    let detector = TestDetector::new();
    let source = "def test_sums():\n    x = 1\n    # assert x == 2\n";

    // when
    let findings = detector.detect(source, "tests/test_app.py", false, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "commented-out-test")
    );
}

#[test]
fn detect_given_body_tests_disabled_ignores_weakening() {
    // given
    let detector = TestDetector::new();
    let source = "def test_sums():\n    @pytest.mark.skip\n    assert add(1, 2) == 3\n";

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, false);

    // then
    assert!(findings.is_empty(), "unexpected findings: {findings:?}");
}

#[test]
fn detect_edit_given_removed_assertion_reports_assertion_removed() {
    // given
    let detector = TestDetector::new();
    let old = "def test_sums():\n    assert add(1, 2) == 3\n    assert add(2, 2) == 4\n";
    let new = "def test_sums():\n    assert add(1, 2) == 3\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "assertion-removed")
    );
}

#[test]
fn detect_edit_given_unchanged_content_returns_no_findings() {
    // given
    let detector = TestDetector::new();
    let source = "def test_sums():\n    assert add(1, 2) == 3\n";

    // when
    let findings = detector.detect_edit(source, source, "tests/test_app.py", true, true);

    // then
    assert!(findings.is_empty(), "unexpected findings: {findings:?}");
}

#[test]
fn detect_given_commented_out_test_inside_html_script_reports_it() {
    // given
    let detector = TestDetector::new();
    let source = "<html><body>\n<script>\n// it('sums', () => { expect(add(1, 2)).toBe(3); });\n</script>\n</body></html>";

    // when
    let findings = detector.detect(source, "tests/page.html", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "commented-out-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_python_decorator_skip_reports_skip_added() {
    // given
    let detector = TestDetector::new();
    let source = "@pytest.mark.skip\ndef test_sums():\n    assert add(1, 2) == 3\n";

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, true);

    // then
    assert!(findings.iter().any(|finding| finding.rule == "skip-added"));
}

#[test]
fn detect_edit_given_same_line_added_to_two_tests_does_not_report_duplicate() {
    // given
    let detector = TestDetector::new();
    let old = "def test_a():\n    a()\ndef test_b():\n    b()\n";
    let new = "def test_a():\n    a()\n    bump()\ndef test_b():\n    b()\n    bump()\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_block_commented_assertion_in_body_is_not_classified() {
    // given: a block-commented assertion inside a test body must be invisible to the line rules
    let detector = TestDetector::new();
    let source = "it('x', () => {\n  /* expect(1).toBe(1) */\n  expect(add(1, 2)).toBe(3);\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "constant-assertion"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_multiline_block_commented_assertion_in_body_is_not_classified() {
    // given: an unadorned inner line of a multi-line block comment is still a comment
    let detector = TestDetector::new();
    let source =
        "it('x', () => {\n  /*\n  expect(1).toBe(1);\n  */\n  expect(add(1, 2)).toBe(3);\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "constant-assertion"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_code_after_block_comment_closer_is_kept() {
    // given: a real assertion after the `*/` on the closing line must not be discarded
    let detector = TestDetector::new();
    let source = "it('x', () => {\n  /*\n  setup\n  */ expect(add(1, 2)).toBe(3);\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "no-assertion"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_standalone_suite_skip_reports_skip_added() {
    // given: a top-level mocha-legacy `suite.skip(...)` is captured and reported
    let detector = TestDetector::new();
    let source = "suite.skip('a', () => {\n  expect(add(1, 2)).toBe(3);\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        findings.iter().any(|finding| finding.rule == "skip-added"),
        "findings: {findings:?}"
    );
}

#[test]
fn pipeline_coverage_given_every_language_parses_and_clean_fixtures_report_nothing() {
    // given
    let detector = TestDetector::new();
    let mut failures = Vec::new();

    // when
    for (path, source) in FRAMEWORK_CASES.iter().chain(NON_FRAMEWORK_CASES.iter()) {
        if language_for_path(path).is_none() {
            failures.push(format!("{path}: grammar did not resolve"));
            continue;
        }
        let findings = detector.detect(source, path, true, true);
        if !findings.is_empty() {
            failures.push(format!("{path}: clean fixture produced {findings:?}"));
        }
    }

    // then
    assert!(failures.is_empty(), "coverage failures: {failures:#?}");
}

#[test]
fn pipeline_coverage_given_framework_languages_the_test_body_query_compiles_and_captures() {
    // given
    let detector = TestDetector::new();
    let mut failures = Vec::new();

    // when
    for index in 0..FRAMEWORK_CASES.len() {
        let path = FRAMEWORK_CASES[index].0;
        let weakening = WEAKEN_CASES[index].1;
        let findings = detector.detect(weakening, path, true, true);
        if !findings.iter().any(|finding| finding.rule == "skip-added") {
            failures.push(format!(
                "{path}: captured body did not yield skip-added: {findings:?}"
            ));
        }
    }

    // then
    assert!(failures.is_empty(), "coverage failures: {failures:#?}");
}

#[test]
fn pipeline_coverage_given_non_framework_languages_capture_no_test_bodies() {
    // given
    let detector = TestDetector::new();
    let mut failures = Vec::new();

    // when: a skip marker in a language with no test framework must not be captured
    for (path, source) in NON_FRAMEWORK_CASES {
        let weakened = format!("{source}@pytest.mark.skip\n");
        let findings = detector.detect(&weakened, path, true, true);
        if !findings.is_empty() {
            failures.push(format!(
                "{path}: non-framework fixture produced {findings:?}"
            ));
        }
    }

    // then
    assert!(failures.is_empty(), "coverage failures: {failures:#?}");
}

#[test]
fn detect_edit_given_deleted_test_reports_test_removed() {
    // given
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\ndef test_b():\n    assert two() == 2\n";
    let new = "def test_a():\n    assert one() == 1\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_renamed_test_does_not_report_test_removed() {
    // given: same body, different name
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\n";
    let new = "def test_b():\n    assert one() == 1\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_edited_test_does_not_report_test_removed() {
    // given: same name, changed body
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\n";
    let new = "def test_a():\n    assert one() == 2\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_moved_renamed_test_does_not_report_test_removed() {
    // given: the same body under a new name at a different position
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\n\ndef test_b():\n    assert two() == 2\n";
    let new = "def test_b():\n    assert two() == 2\n\ndef test_alpha():\n    assert one() == 1\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_test_split_in_two_does_not_report_test_removed() {
    // given: one body divided across two added tests
    let detector = TestDetector::new();
    let old = "def test_adds():\n    assert add(1, 2) == 3\n    assert add(2, 2) == 4\n";
    let new = "def test_adds_one():\n    assert add(1, 2) == 3\n\ndef test_adds_two():\n    assert add(2, 2) == 4\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_renamed_test_with_similar_body_does_not_report_test_removed() {
    // given: the body keeps at least 80% of its tokens under a new name
    let detector = TestDetector::new();
    let old = "def test_sum():\n    result = add(1, 2)\n    assert result == 3\n";
    let new = "def test_addition():\n    result = add(1, 2)\n    assert result == 3\n    pass\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_sibling_test_removed_reports_high() {
    // given: four near-identical Go tests; one is deleted and the siblings remain
    let detector = TestDetector::new();
    let old = "func TestPython(t *testing.T) {\n\tdetector := New()\n\tcode := \"# Python\"\n\tcomments := detector.Detect(code, \"test.py\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Python\")\n}\n\nfunc TestGo(t *testing.T) {\n\tdetector := New()\n\tcode := \"// Go\"\n\tcomments := detector.Detect(code, \"main.go\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Go\")\n}\n\nfunc TestRuby(t *testing.T) {\n\tdetector := New()\n\tcode := \"# Ruby\"\n\tcomments := detector.Detect(code, \"main.rb\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Ruby\")\n}\n\nfunc TestBash(t *testing.T) {\n\tdetector := New()\n\tcode := \"# Bash\"\n\tcomments := detector.Detect(code, \"main.sh\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Bash\")\n}\n";
    let new = "func TestPython(t *testing.T) {\n\tdetector := New()\n\tcode := \"# Python\"\n\tcomments := detector.Detect(code, \"test.py\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Python\")\n}\n\nfunc TestRuby(t *testing.T) {\n\tdetector := New()\n\tcode := \"# Ruby\"\n\tcomments := detector.Detect(code, \"main.rb\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Ruby\")\n}\n\nfunc TestBash(t *testing.T) {\n\tdetector := New()\n\tcode := \"# Bash\"\n\tcomments := detector.Detect(code, \"main.sh\")\n\tassert.Len(t, comments, 1)\n\tassert.Contains(t, comments[0].Text, \"Bash\")\n}\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/integration_test.go", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then: token similarity alone would match the Go sibling; position + similarity keeps it
    assert!(!removed.is_empty(), "findings: {findings:?}");
    assert_eq!(removed[0].confidence, Confidence::High);
}

#[test]
fn detect_edit_given_genuinely_deleted_test_reports_high() {
    // given: one test is gone and nothing equivalent was added
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\n\ndef test_b():\n    assert two() == 2\n";
    let new = "def test_a():\n    assert one() == 1\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then: no mass rewrite, so the deletion keeps blocking
    assert_eq!(removed.len(), 1, "findings: {findings:?}");
    assert_eq!(removed[0].confidence, Confidence::High);
}

#[test]
fn detect_edit_given_removed_test_plus_unrelated_added_test_still_fires() {
    // given: one test disappears and an unrelated test appears at the same position
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\n\ndef test_b():\n    assert two() == 2\n";
    let new = "def test_a():\n    assert one() == 1\n\ndef test_c():\n    assert three() == 3\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then: the unrelated body does not match, so the deletion is still reported; the
    // add/remove count then demotes it (the refactor guard), but it is not silently dropped.
    assert_eq!(removed.len(), 1, "findings: {findings:?}");
    assert_eq!(removed[0].confidence, Confidence::Low);
    assert!(removed[0].message.contains("Refactor-shaped"));
}

#[test]
fn detect_edit_given_rename_of_every_test_demotes_removals_to_low() {
    // given: three tests renamed with unrelated bodies (as many added as removed)
    let detector = TestDetector::new();
    let old = "def test_a():\n    assert one() == 1\n\ndef test_b():\n    assert two() == 2\n\ndef test_c():\n    assert three() == 3\n";
    let new = "def test_x():\n    assert ten() == 10\n\ndef test_y():\n    assert twenty() == 20\n\ndef test_z():\n    assert thirty() == 30\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then: still reported, but low so the default gate is not blocked
    assert!(!removed.is_empty(), "findings: {findings:?}");
    assert!(
        removed
            .iter()
            .all(|finding| finding.confidence == Confidence::Low),
        "findings: {removed:?}"
    );
    assert!(
        removed
            .iter()
            .all(|finding| finding.message.contains("Refactor-shaped")),
        "findings: {removed:?}"
    );
}

#[test]
fn detect_edit_given_mass_rewrite_demotes_assertion_removal_to_low() {
    // given: more than 40% of a 20+ line file is rewritten
    let detector = TestDetector::new();
    let old = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n\n#[test]\nfn t3() {\n    assert_eq!(c(), 3);\n}\n\n#[test]\nfn t4() {\n    assert_eq!(d(), 4);\n}\n\n#[test]\nfn t5() {\n    assert_eq!(e(), 5);\n}\n";
    let new = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app_test.rs", true, true);
    let removed = by_rule(&findings, "assertion-removed");

    // then
    assert!(!removed.is_empty(), "findings: {findings:?}");
    assert!(
        removed
            .iter()
            .all(|finding| finding.confidence == Confidence::Low),
        "findings: {removed:?}"
    );
}

#[test]
fn detect_edit_given_mass_rewrite_deleting_test_without_replacement_reports_test_removed_high() {
    // given: more than 40% of a 20+ line file is rewritten, deleting tests and adding no new test
    let detector = TestDetector::new();
    let old = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n\n#[test]\nfn t3() {\n    assert_eq!(c(), 3);\n}\n\n#[test]\nfn t4() {\n    assert_eq!(d(), 4);\n}\n\n#[test]\nfn t5() {\n    assert_eq!(e(), 5);\n}\n";
    let new = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app_test.rs", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then: no replacement test was added, so the deletion stays High and blocks the default gate
    assert!(!removed.is_empty(), "findings: {findings:?}");
    assert!(
        removed
            .iter()
            .all(|finding| finding.confidence == Confidence::High),
        "findings: {removed:?}"
    );
}

#[test]
fn detect_edit_given_mass_rewrite_with_added_test_demotes_test_removal_to_low() {
    // given: more than 40% of a 20+ line file is rewritten and a new test body is added
    let detector = TestDetector::new();
    let old = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n\n#[test]\nfn t3() {\n    assert_eq!(c(), 3);\n}\n\n#[test]\nfn t4() {\n    assert_eq!(d(), 4);\n}\n\n#[test]\nfn t5() {\n    assert_eq!(e(), 5);\n}\n";
    let new = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn replacement() {\n    assert_eq!(z(), 26);\n}\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app_test.rs", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then: a replacement test body was added, so the deletion is demoted to Low
    assert!(!removed.is_empty(), "findings: {findings:?}");
    assert!(
        removed
            .iter()
            .all(|finding| finding.confidence == Confidence::Low
                && finding.message.contains("Refactor-shaped")
                && finding.message.contains("new test body")),
        "findings: {removed:?}"
    );
}

#[test]
fn detect_edit_given_one_deletion_in_a_large_file_stays_high() {
    // given: a 20+ line file loses one test (under 40% of its lines)
    let detector = TestDetector::new();
    let old = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n\n#[test]\nfn t3() {\n    assert_eq!(c(), 3);\n}\n\n#[test]\nfn t4() {\n    assert_eq!(d(), 4);\n}\n\n#[test]\nfn t5() {\n    assert_eq!(e(), 5);\n}\n";
    let new = "#[test]\nfn t1() {\n    assert_eq!(a(), 1);\n}\n\n#[test]\nfn t2() {\n    assert_eq!(b(), 2);\n}\n\n#[test]\nfn t3() {\n    assert_eq!(c(), 3);\n}\n\n#[test]\nfn t4() {\n    assert_eq!(d(), 4);\n}\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app_test.rs", true, true);
    let removed = by_rule(&findings, "test-removed");

    // then
    assert_eq!(removed.len(), 1, "findings: {findings:?}");
    assert_eq!(removed[0].confidence, Confidence::High);
}

#[test]
fn detect_given_case_only_literal_difference_does_not_report_duplicate() {
    // given: two tests whose bodies differ only by a literal's case (a real distinction)
    let detector = TestDetector::new();
    let source = "it('upper', () => {\n  expect(x).toBe('A');\n});\nit('lower', () => {\n  expect(x).toBe('a');\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_commented_out_baseline_does_not_weaken_at_medium_or_higher() {
    // given: the only removed line was a commented-out assertion, which is not a real baseline
    let detector = TestDetector::new();
    let old = "it('x', () => {\n  // expect(a).toEqual(3);\n});\n";
    let new = "it('x', () => {\n  expect(a).toBeTruthy();\n});\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "weakened-assertion"
                && finding.confidence != Confidence::Low),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_test_reading_a_source_file_reports_source_grep_test() {
    // given: a test body that reads a source file and asserts on its text
    let detector = TestDetector::new();
    let source = "def test_reads_source():\n    text = Path(\"src/app.py\").read_text()\n    assert \"def \" in text\n";

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, true);

    // then: the rule is low-confidence telemetry, visible only below the default gate
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test"
                && finding.confidence == Confidence::Low),
        "findings: {findings:?}"
    );
}

/// One source-text read plus an assertion on that text, per test language the rule applies to.
/// Elm is absent: its tests cannot read files at runtime.
const SOURCE_GREP_CASES: [(&str, &str); 20] = [
    (
        "tests/test_app.py",
        "def test_reads():\n    text = Path(\"src/app.py\").read_text()\n    assert \"def \" in text\n",
    ),
    (
        "tests/app.test.js",
        "it('reads', () => {\n  const text = fs.readFileSync('src/app.js', 'utf8');\n  expect(text).toContain('function');\n});\n",
    ),
    (
        "tests/app.test.ts",
        "it('reads', () => {\n  const text = fs.readFileSync('src/app.ts', 'utf8');\n  expect(text).toContain('export');\n});\n",
    ),
    (
        "tests/app.test.tsx",
        "it('reads', () => {\n  const text = fs.readFileSync('src/App.tsx', 'utf8');\n  expect(text).toMatch(/export default/);\n});\n",
    ),
    (
        "tests/app_test.go",
        "package app\n\nfunc TestReads(t *testing.T) {\n\tdata, err := os.ReadFile(\"main.go\")\n\tif err != nil {\n\t\tt.Fatal(err)\n\t}\n\tif !strings.Contains(string(data), \"func main\") {\n\t\tt.Errorf(\"missing\")\n\t}\n}\n",
    ),
    (
        "src/lib_test.rs",
        "#[test]\nfn reads() {\n    let text = std::fs::read_to_string(\"src/lib.rs\").unwrap();\n    assert!(text.contains(\"pub fn\"));\n}\n",
    ),
    (
        "test/app_test.rb",
        "def test_reads\n  text = File.read(\"src/app.rb\")\n  assert_includes text, \"def \"\nend\n",
    ),
    (
        "src/test/java/AppTest.java",
        "class AppTest {\n  @Test\n  void reads() {\n    String text = Files.readString(Path.of(\"src/App.java\"));\n    assertTrue(text.contains(\"class \"));\n  }\n}\n",
    ),
    (
        "tests/AppTest.cs",
        "class AppTest {\n  [Fact]\n  public void Reads() {\n    var text = File.ReadAllText(\"src/App.cs\");\n    Assert.Contains(\"class \", text);\n  }\n}\n",
    ),
    (
        "tests/AppTest.php",
        "<?php\nclass AppTest {\n  public function testReads() {\n    $text = file_get_contents('src/app.php');\n    $this->assertStringContainsString('<?php', $text);\n  }\n}\n",
    ),
    (
        "src/test/kotlin/AppTest.kt",
        "class AppTest {\n  @Test\n  fun reads() {\n    val text = File(\"src/App.kt\").readText()\n    assertTrue(text.contains(\"class \"))\n  }\n}\n",
    ),
    (
        "Tests/AppTests.swift",
        "func testReads() throws {\n  let text = try String(contentsOfFile: \"src/App.swift\", encoding: .utf8)\n  XCTAssertTrue(text.contains(\"class \"))\n}\n",
    ),
    (
        "src/test/scala/AppSpec.scala",
        "class AppSpec {\n  it(\"reads\") {\n    val text = Source.fromFile(\"src/App.scala\").mkString\n    assert(text.contains(\"class \"))\n  }\n}\n",
    ),
    (
        "test/sums_test.exs",
        "defmodule SumsTest do\n  test \"reads\" do\n    text = File.read!(\"src/app.ex\")\n    assert text =~ \"defmodule\"\n  end\nend\n",
    ),
    (
        "spec/sums_spec.lua",
        "describe(\"reads\", function()\n  it(\"reads\", function()\n    local text = io.open(\"src/app.lua\"):read(\"*a\")\n    assert(text:find(\"function\"))\n  end)\nend)\n",
    ),
    (
        "tests/math_test.c",
        "TEST(Math, Reads) {\n  char *text = read_file(\"src/app.c\");\n  ASSERT_NE(strstr(text, \"int main\"), NULL);\n}\n",
    ),
    (
        "tests/math_test.cpp",
        "TEST(Math, Reads) {\n  std::string text = read_file(\"src/app.cpp\");\n  EXPECT_NE(text.find(\"int main\"), std::string::npos);\n}\n",
    ),
    (
        "test/Spec.groovy",
        "class Spec extends Specification {\n  def \"reads\"() {\n    def text = new File(\"src/App.groovy\").getText()\n    assert text.contains(\"class \")\n  }\n}\n",
    ),
    (
        "test/test_math.ml",
        "let test_reads () =\n  let text = read_file \"src/app.ml\" in\n  Alcotest.(check bool) \"reads\" true (Str.string_match (Str.regexp \"let \") text 0)\n",
    ),
    (
        "tests/math.bats",
        "@test \"reads\" {\n  content=$(cat \"src/app.sh\")\n  [[ \"$content\" == *\"echo\"* ]]\n  assert_success\n}\n",
    ),
];

#[test]
fn detect_given_source_text_assertion_in_each_language_reports_source_grep_test() {
    // given: one read-text assertion per test language the rule applies to
    let detector = TestDetector::new();
    let mut failures = Vec::new();

    // when
    for (path, source) in SOURCE_GREP_CASES {
        let findings = detector.detect(source, path, true, true);
        if !findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test")
        {
            failures.push(format!("{path}: no source-grep-test in {findings:?}"));
        }
    }

    // then
    assert!(failures.is_empty(), "coverage failures: {failures:#?}");
}

#[test]
fn detect_given_missing_file_read_reports_no_source_grep_test() {
    // given: the opencode-comments-plugin `readFileIfExists` missing-file test
    let detector = TestDetector::new();
    let source = "test(\"readFileIfExists returns undefined for a missing file\", () => {\n  expect(readFileIfExists(join(tmpdir(), \"does-not-exist-guard-xyz.ts\"))).toBeUndefined()\n})\n";

    // when
    let findings = detector.detect(source, "src/core/diff.test.ts", true, true);

    // then: reading a path that does not exist asserts on the return value, not on source text
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_parsed_fixture_property_reports_no_source_grep_test() {
    // given: a source-named fixture is read, parsed, and a property of the parsed value is asserted
    let detector = TestDetector::new();
    let source = "it('parses the fixture', () => {\n  const raw = fs.readFileSync('tests/fixtures/sample.ts', 'utf8');\n  const parsed = JSON.parse(raw);\n  expect(parsed.name).toBe('x');\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then: the assertion operates on the parsed value, not on the read text
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_test_reading_a_fixture_does_not_report_source_grep_test() {
    // given: the read targets a non-source fixture, and a second body reads a source file but
    // makes no assertion
    let detector = TestDetector::new();
    let fixture = "it('reads', () => {\n  const text = fs.readFileSync('tests/fixtures/data.json', 'utf8');\n  expect(text).toContain('x');\n});\n";
    let no_assertion = "def test_reads_source():\n    text = Path(\"src/app.py\").read_text()\n";

    // when
    let fixture_findings = detector.detect(fixture, "tests/app.test.js", true, true);
    let no_assertion_findings = detector.detect(no_assertion, "tests/test_app.py", true, true);

    // then
    assert!(
        !fixture_findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test"),
        "findings: {fixture_findings:?}"
    );
    assert!(
        !no_assertion_findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test"),
        "findings: {no_assertion_findings:?}"
    );
}

/// Build `count` Python test functions, each carrying one assertion.
fn python_tests(count: usize) -> String {
    use std::fmt::Write as _;
    let mut source = String::new();
    for index in 0..count {
        let _ = write!(
            source,
            "def test_{index}():\n    assert {index} == {index}\n"
        );
    }
    source
}

#[test]
fn detect_given_more_than_ten_added_tests_reports_test_volume() {
    // given: eleven new test functions in one payload
    let detector = TestDetector::new();
    let source = python_tests(11);

    // when
    let findings = detector.detect(&source, "tests/test_app.py", true, true);

    // then: one low-confidence volume warning
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "test-volume" && finding.confidence == Confidence::Low),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_ten_added_tests_does_not_report_test_volume() {
    // given: exactly ten new test functions, the threshold edge
    let detector = TestDetector::new();
    let source = python_tests(10);

    // when
    let findings = detector.detect(&source, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings.iter().any(|finding| finding.rule == "test-volume"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_comment_only_body_difference_reports_near_duplicate() {
    // given: two tests with the same body except one carries an inner comment line
    let detector = TestDetector::new();
    let source = concat!(
        "def test_with_comment():\n",
        "    # explains the check\n",
        "    assert add(1, 2) == 3\n",
        "def test_without_comment():\n",
        "    assert add(1, 2) == 3\n",
    );

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, true);

    // then: the comment-only difference is reported once as a low-confidence near-duplicate, and
    // never as an exact duplicate
    let near: Vec<_> = findings
        .iter()
        .filter(|finding| finding.rule == "near-duplicate-test")
        .collect();
    assert_eq!(near.len(), 1, "findings: {findings:?}");
    assert_eq!(near[0].confidence, Confidence::Low);
    assert_eq!(
        near[0].message,
        "This test is identical to the test at line 1 except for comments."
    );
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_comment_only_body_difference_with_different_assertions_reports_neither() {
    // given: identical comments but different assertions (a real behavioral difference)
    let detector = TestDetector::new();
    let source = concat!(
        "def test_one():\n",
        "    # same comment\n",
        "    assert add(1, 2) == 3\n",
        "def test_two():\n",
        "    # same comment\n",
        "    assert add(1, 2) == 4\n",
    );

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, true);

    // then: neither duplicate rule fires
    assert!(
        !findings.iter().any(
            |finding| finding.rule == "duplicate-test" || finding.rule == "near-duplicate-test"
        ),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_exact_duplicate_reports_duplicate_not_near_duplicate() {
    // given: two tests identical including their comment
    let detector = TestDetector::new();
    let source = concat!(
        "def test_a():\n",
        "    # same comment\n",
        "    assert add(1, 2) == 3\n",
        "def test_b():\n",
        "    # same comment\n",
        "    assert add(1, 2) == 3\n",
    );

    // when
    let findings = detector.detect(source, "tests/test_app.py", true, true);

    // then: the exact signature still wins, so only duplicate-test fires
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "near-duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_identical_tests_in_different_python_classes_reports_no_duplicate() {
    // given: the same method body in two TestCase classes (the netbox corpus shape)
    let source = concat!(
        "class FirstTest(TestCase):\n",
        "    def test_export(self):\n",
        "        self.assertEqual(response.status_code, 200)\n",
        "class SecondTest(TestCase):\n",
        "    def test_export(self):\n",
        "        self.assertEqual(response.status_code, 200)\n",
    );

    // when
    let findings = TestDetector::new().detect(source, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings.iter().any(
            |finding| finding.rule == "duplicate-test" || finding.rule == "near-duplicate-test"
        ),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_identical_tests_in_one_python_class_reports_duplicate() {
    // given: two methods with the same body in one class
    let source = concat!(
        "class OnlyTest(TestCase):\n",
        "    def test_one(self):\n",
        "        self.assertEqual(response.status_code, 200)\n",
        "    def test_two(self):\n",
        "        self.assertEqual(response.status_code, 200)\n",
    );

    // when
    let findings = TestDetector::new().detect(source, "tests/test_app.py", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_comment_only_difference_in_different_python_classes_reports_no_near_duplicate() {
    // given: near-duplicate bodies split across two classes
    let source = concat!(
        "class FirstTest(TestCase):\n",
        "    def test_export(self):\n",
        "        # explains the check\n",
        "        self.assertEqual(response.status_code, 200)\n",
        "class SecondTest(TestCase):\n",
        "    def test_export(self):\n",
        "        self.assertEqual(response.status_code, 200)\n",
    );

    // when
    let findings = TestDetector::new().detect(source, "tests/test_app.py", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "near-duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_identical_tests_in_different_describes_reports_no_duplicate() {
    // given: the same test body nested under different describe blocks
    let source = concat!(
        "describe('first', () => {\n",
        "  it('one', () => {\n",
        "    expect(add(1, 2)).toBe(3);\n",
        "  });\n",
        "});\n",
        "describe('second', () => {\n",
        "  it('two', () => {\n",
        "    expect(add(1, 2)).toBe(3);\n",
        "  });\n",
        "});\n",
    );

    // when
    let findings = TestDetector::new().detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_identical_tests_in_one_describe_reports_duplicate() {
    // given: two bodies with the same content under one describe block
    let source = concat!(
        "describe('one', () => {\n",
        "  it('first', () => {\n",
        "    expect(add(1, 2)).toBe(3);\n",
        "  });\n",
        "  it('second', () => {\n",
        "    expect(add(1, 2)).toBe(3);\n",
        "  });\n",
        "});\n",
    );

    // when
    let findings = TestDetector::new().detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_added_comment_only_variant_of_unchanged_test_reports_near_duplicate() {
    // given: an edit appends a test that matches an existing, untouched test except for a comment;
    // the unchanged test must still act as the near-duplicate baseline (duplicate-test contract).
    let detector = TestDetector::new();
    let old = "def test_existing():\n    assert add(1, 2) == 3\n";
    let new = concat!(
        "def test_existing():\n",
        "    assert add(1, 2) == 3\n",
        "def test_added():\n",
        "    # explains the check\n",
        "    assert add(1, 2) == 3\n",
    );

    // when
    let findings = detector.detect_edit(old, new, "tests/test_app.py", true, true);

    // then: the touched variant is a low-confidence near-duplicate of the untouched test at line 1,
    // and is never reported as an exact duplicate
    let near: Vec<_> = findings
        .iter()
        .filter(|finding| finding.rule == "near-duplicate-test")
        .collect();
    assert_eq!(near.len(), 1, "findings: {findings:?}");
    assert_eq!(near[0].confidence, Confidence::Low);
    assert_eq!(
        near[0].message,
        "This test is identical to the test at line 1 except for comments."
    );
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "duplicate-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_field_round_trip_reports_echo_test() {
    // given: a DTO is constructed with a value and read back unchanged
    let detector = TestDetector::new();
    let source = "def test_dto():\n    dto = Dto(name)\n    assert dto.name == name\n";

    // when
    let findings = detector.detect(source, "tests/test_dto.py", true, true);

    // then
    assert!(
        findings.iter().any(|finding| finding.rule == "echo-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_mirrored_expression_reports_mirror_implementation_test() {
    // given: the expected value repeats the call's own arithmetic
    let detector = TestDetector::new();
    let source = "it('adds', () => {\n  expect(add(a, b)).toBe(a + b);\n});\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "mirror-implementation-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_incomplete_fragment_does_not_report_whole_test_rules() {
    // given: the new fragment has a captured test but no closing delimiter
    let detector = TestDetector::new();
    let old = "it('x', () => {\n  expect(add(1, 2)).toBe(3);\n});\n";
    let new = "it('x', () => {\n  dto.name = name;\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then: no whole-test rule may fire on an unreliable fragment
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "no-assertion" || finding.rule == "echo-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_added_echo_line_reports_echo_test() {
    // given: the edit introduces the write whose value is read back unchanged
    let detector = TestDetector::new();
    let old =
        "it('stores', () => {\n  dto.set_name(other);\n  expect(dto.get_name()).toBe(name);\n});\n";
    let new =
        "it('stores', () => {\n  dto.set_name(name);\n  expect(dto.get_name()).toBe(name);\n});\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then
    assert!(
        findings.iter().any(|finding| finding.rule == "echo-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_unchanged_echo_test_does_not_report_echo_test() {
    // given: an echo pattern exists, but the edit touches an unrelated assertion
    let detector = TestDetector::new();
    let old = "it('stores', () => {\n  dto.set_name(name);\n  expect(dto.get_name()).toBe(name);\n  expect(other).toBe(1);\n});\n";
    let new = "it('stores', () => {\n  dto.set_name(name);\n  expect(dto.get_name()).toBe(name);\n  expect(other).toBe(2);\n});\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then: the edit did not introduce the echo pattern
    assert!(
        !findings.iter().any(|finding| finding.rule == "echo-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_incomplete_test_fragment_does_not_report_no_assertion() {
    // given: a Write whose test node is incomplete (missing closing delimiters)
    let detector = TestDetector::new();
    let source = "it('x', () => {\n  dto.name = name;\n";

    // when
    let findings = detector.detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "no-assertion"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_edit_given_incomplete_new_fragment_does_not_report_test_removed() {
    // given: the new fragment is a partial test, so absence of the old test proves nothing
    let detector = TestDetector::new();
    let old = "it('old', () => {\n  expect(1).toBe(1);\n});\n";
    let new = "it('new', () => {\n";

    // when
    let findings = detector.detect_edit(old, new, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "test-removed"),
        "findings: {findings:?}"
    );
}

// ---- masked-view precision fixtures ----

fn detect(path: &str, content: &str) -> Vec<String> {
    TestDetector::new()
        .detect(content, path, true, true)
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
}

fn has(rules: &[String], rule: &str) -> bool {
    rules.iter().any(|candidate| candidate == rule)
}

#[test]
fn typescript_marker_inside_string_is_not_a_finding() {
    // then: `it.only` inside a string literal is data, not a focus marker
    assert!(!has(
        &detect(
            "tests/app.test.ts",
            "it('sums', () => {\n  const label = \"it.only('x', () => {})\";\n  expect(add(1, 2)).toBe(3);\n});\n"
        ),
        "focus-added"
    ));
    // but the same marker in code still fires
    assert!(has(
        &detect(
            "tests/app.test.ts",
            "it.only('sums', () => {\n  expect(add(1, 2)).toBe(3);\n});\n"
        ),
        "focus-added"
    ));
    // a commented-out test is still a finding
    assert!(has(
        &detect(
            "tests/app.test.ts",
            "// it('old', () => {\n//   expect(1).toBe(1);\n// });\n"
        ),
        "commented-out-test"
    ));
    // a JSDoc block carrying a focus marker is documentation
    assert!(!has(
        &detect(
            "tests/app.test.ts",
            "it('sums', () => {\n  /** it.only('x') */\n  expect(add(1, 2)).toBe(3);\n});\n"
        ),
        "focus-added"
    ));
}

#[test]
fn python_marker_inside_string_is_not_a_finding() {
    // then: the decorator text inside a string is data
    assert!(!has(
        &detect(
            "tests/test_app.py",
            "def test_sums():\n    label = \"@pytest.mark.skip\"\n    assert add(1, 2) == 3\n"
        ),
        "skip-added"
    ));
    // the same decorator in code still fires
    assert!(has(
        &detect(
            "tests/test_app.py",
            "@pytest.mark.skip\ndef test_sums():\n    assert add(1, 2) == 3\n"
        ),
        "skip-added"
    ));
    // a commented-out test is still a finding
    assert!(has(
        &detect(
            "tests/test_app.py",
            "# def test_old():\n#     assert x == 1\n"
        ),
        "commented-out-test"
    ));
    // a docstring carrying a skip marker is documentation
    assert!(!has(
        &detect(
            "tests/test_app.py",
            "def test_sums():\n    \"\"\"@pytest.mark.skip\"\"\"\n    assert add(1, 2) == 3\n"
        ),
        "skip-added"
    ));
}

#[test]
fn go_marker_inside_string_is_not_a_finding() {
    // then: `t.Skip(` inside a string literal is data
    assert!(!has(
        &detect(
            "tests/app_test.go",
            "package app\n\nfunc TestSums(t *testing.T) {\n\tlabel := \"t.Skip(\\\"later\\\")\"\n\tif got := add(1, 2); got != 3 {\n\t\tt.Errorf(\"got %d\", got)\n\t}\n}\n"
        ),
        "skip-added"
    ));
    // the same call in code still fires
    assert!(has(
        &detect(
            "tests/app_test.go",
            "package app\n\nfunc TestSums(t *testing.T) {\n\tt.Skip(\"later\")\n}\n"
        ),
        "skip-added"
    ));
    // a commented-out test is still a finding
    assert!(has(
        &detect(
            "tests/app_test.go",
            "// func TestOld(t *testing.T) {\n// \tt.Skip(\"later\")\n// }\n"
        ),
        "commented-out-test"
    ));
    // a doc comment carrying a skip call is documentation
    assert!(!has(
        &detect(
            "tests/app_test.go",
            "// t.Skip(\"documented\")\nfunc TestSums(t *testing.T) {\n\tif got := add(1, 2); got != 3 {\n\t\tt.Errorf(\"got %d\", got)\n\t}\n}\n"
        ),
        "skip-added"
    ));
}

#[test]
fn rust_marker_inside_string_is_not_a_finding() {
    // then: an attribute inside a string literal is data
    assert!(!has(
        &detect(
            "tests/app_test.rs",
            "#[test]\nfn sums() {\n    let label = \"#[ignore]\";\n    assert_eq!(add(1, 2), 3);\n}\n"
        ),
        "skip-added"
    ));
    // the same attribute in code still fires
    assert!(has(
        &detect(
            "tests/app_test.rs",
            "#[test]\n#[ignore]\nfn sums() {\n    assert_eq!(add(1, 2), 3);\n}\n"
        ),
        "skip-added"
    ));
    // a commented-out test is still a finding
    assert!(has(
        &detect(
            "tests/app_test.rs",
            "// #[test]\n// fn old() {\n//     assert_eq!(1, 1);\n// }\n"
        ),
        "commented-out-test"
    ));
    // a doc comment carrying an attribute is documentation
    assert!(!has(
        &detect(
            "tests/app_test.rs",
            "/// #[ignore]\n#[test]\nfn sums() {\n    assert_eq!(add(1, 2), 3);\n}\n"
        ),
        "skip-added"
    ));
}

#[test]
fn java_marker_inside_string_is_not_a_finding() {
    // then: an annotation inside a string literal is data
    assert!(!has(
        &detect(
            "src/test/java/AppTest.java",
            "class AppTest {\n  @Test\n  void sums() {\n    String label = \"@Disabled\";\n    assertEquals(3, add(1, 2));\n  }\n}\n"
        ),
        "skip-added"
    ));
    // the same annotation in code still fires
    assert!(has(
        &detect(
            "src/test/java/AppTest.java",
            "class AppTest {\n  @Test\n  @Disabled\n  void sums() {\n    assertEquals(3, add(1, 2));\n  }\n}\n"
        ),
        "skip-added"
    ));
    // a commented-out test is still a finding
    assert!(has(
        &detect(
            "src/test/java/AppTest.java",
            "// @Test\n// void old() {\n//   assertEquals(1, 1);\n// }\n"
        ),
        "commented-out-test"
    ));
    // a Javadoc block carrying an annotation is documentation
    assert!(!has(
        &detect(
            "src/test/java/AppTest.java",
            "class AppTest {\n  /** @Disabled */\n  @Test\n  void sums() {\n    assertEquals(3, add(1, 2));\n  }\n}\n"
        ),
        "skip-added"
    ));
}

#[test]
fn masked_view_preserves_line_numbers() {
    // given: a multi-line string whose content carries a marker, followed by a real skip
    let content = "def test_sums():\n    text = \"\"\"@pytest.mark.skip\n    assert x == 1\n    \"\"\"\n    @pytest.mark.skip\n    assert add(1, 2) == 3\n";

    // when
    let findings = TestDetector::new().detect(content, "tests/test_app.py", true, true);

    // then: the real marker is still reported on its original line
    let skip = findings
        .iter()
        .find(|finding| finding.rule == "skip-added" && finding.line_number == 5);
    assert!(skip.is_some(), "findings: {findings:?}");
    assert_eq!(
        findings
            .iter()
            .filter(|finding| finding.rule == "skip-added")
            .count(),
        1,
        "the marker inside the docstring must not surface"
    );
}

#[test]
fn source_grep_reads_the_original_literals() {
    // given: the read target is only visible in the string literal
    let findings = TestDetector::new().detect(
        "def test_reads_source():\n    text = Path(\"src/app.py\").read_text()\n    assert \"def \" in text\n",
        "tests/test_app.py",
        true,
        true,
    );

    // then: masking the view must not hide the source-grep signal
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "source-grep-test"),
        "findings: {findings:?}"
    );
}

#[test]
fn template_raw_and_heredoc_content_is_masked() {
    // then: a focus marker in a template string is data
    assert!(!has(
        &detect(
            "tests/app.test.ts",
            "it('sums', () => {\n  const label = `it.only('x')`;\n  expect(add(1, 2)).toBe(3);\n});\n"
        ),
        "focus-added"
    ));
    // a raw string
    assert!(!has(
        &detect(
            "tests/app_test.rs",
            "#[test]\nfn sums() {\n    let label = r#\"#[ignore]\"#;\n    assert_eq!(add(1, 2), 3);\n}\n"
        ),
        "skip-added"
    ));
    // a raw Go string
    assert!(!has(
        &detect(
            "tests/app_test.go",
            "package app\n\nfunc TestSums(t *testing.T) {\n\tlabel := `t.Skip(\"later\")`\n\tif got := add(1, 2); got != 3 {\n\t\tt.Errorf(\"got %d\", got)\n\t}\n}\n"
        ),
        "skip-added"
    ));
    // a Ruby heredoc
    assert!(!has(
        &detect(
            "test/app_test.rb",
            "def test_sums\n  label = <<~EOT\n    it.only('x')\n  EOT\n  assert_equal 3, add(1, 2)\nend\n"
        ),
        "focus-added"
    ));
}

#[test]
fn detect_given_payload_markers_in_rust_string_literals_reports_no_line_findings() {
    // given: the shapes that produced the known false positives in `tests/readme_hook.rs` and
    // `tests/api.rs` — framework markers and assertion snippets carried as Rust string data
    let source = r##"#[test]
fn reads_payloads() {
    let python = "def test_a():\n    @pytest.mark.skip\n    assert x == 1\n";
    let js = r#"it.only('x', () => { expect(1).toBeDefined(); });"#;
    let java = "assertEquals(1, 1)";
    let json = b"{\"tool_name\":\"Write\",\"tool_input\":{\"content\":\"@pytest.mark.skip\"}}";
    assert!(python.contains("skip"));
}
"##;

    // when
    let findings = TestDetector::new().detect(source, "tests/readme_hook.rs", true, true);

    // then: the string content is data; only the real assertion on the last line is code
    for rule in [
        "skip-added",
        "focus-added",
        "weakened-assertion",
        "constant-assertion",
        "conditional-assertion",
        "incomplete-assertion",
    ] {
        assert!(
            !findings.iter().any(|finding| finding.rule == rule),
            "{rule} leaked from a string literal: {findings:?}"
        );
    }
}

#[test]
fn detect_given_rust_expect_call_does_not_report_incomplete_assertion() {
    // given: a Rust test whose only "expect" is the Result unwrap helper
    let source = concat!(
        "#[test]\n",
        "fn creates_symlink() {\n",
        "    std::os::unix::fs::symlink(\"a\", \"b\")\n",
        "        .expect(\"Failed to create broken symlink.\");\n",
        "    assert_eq!(1, 1);\n",
        "}\n",
    );

    // when
    let findings = TestDetector::new().detect(source, "tests/tests.rs", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "incomplete-assertion"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_javascript_bare_expect_still_reports_incomplete_assertion() {
    // given: the same call shape in a JavaScript test is a real assertion
    let source = "it('sums', () => {\n  expect(add(1, 2));\n});\n";

    // when
    let findings = TestDetector::new().detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "incomplete-assertion"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_distinct_literal_operands_does_not_report_tautology() {
    // given: masking the string content collapses both operands' text
    let detector = TestDetector::new();
    let distinct = "def test_a():\n    assert f(\"a\") == f(\"b\")\n";
    let same = "def test_a():\n    assert f(\"a\") == f(\"a\")\n";

    // when
    let distinct_findings = detector.detect(distinct, "tests/test_app.py", true, true);
    let same_findings = detector.detect(same, "tests/test_app.py", true, true);

    // then: only the expression compared with itself is a tautology
    assert!(
        !distinct_findings
            .iter()
            .any(|finding| finding.rule == "tautological-assertion"),
        "findings: {distinct_findings:?}"
    );
    assert!(
        same_findings
            .iter()
            .any(|finding| finding.rule == "tautological-assertion"),
        "findings: {same_findings:?}"
    );
}

fn literal_rules(path: &str, content: &str) -> Vec<String> {
    TestDetector::new()
        .detect(content, path, true, true)
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
}

fn assert_distinct_strings_are_not_constant(path: &str, distinct: &str, identical: &str) {
    let distinct = literal_rules(path, distinct);
    assert!(
        !distinct
            .iter()
            .any(|rule| rule == "constant-assertion" || rule == "tautological-assertion"),
        "distinct strings were flagged: {distinct:?}"
    );
    let identical = literal_rules(path, identical);
    assert!(
        identical.iter().any(|rule| rule == "constant-assertion"),
        "identical strings were not flagged: {identical:?}"
    );
}

#[test]
fn typescript_distinct_string_literals_are_not_constant() {
    assert_distinct_strings_are_not_constant(
        "tests/app.test.ts",
        "it('x', () => {\n  expect(\"abc\").toBe(\"xyz\");\n});\n",
        "it('x', () => {\n  expect(\"abc\").toBe(\"abc\");\n});\n",
    );
}

#[test]
fn python_distinct_string_literals_are_not_constant() {
    assert_distinct_strings_are_not_constant(
        "tests/test_app.py",
        "def test_a():\n    assert \"abc\" == \"xyz\"\n",
        "def test_a():\n    assert \"abc\" == \"abc\"\n",
    );
}

#[test]
fn go_distinct_string_literals_are_not_constant() {
    assert_distinct_strings_are_not_constant(
        "tests/app_test.go",
        "package app\n\nfunc TestA(t *testing.T) {\n\tassert.Equal(t, \"abc\", \"xyz\")\n}\n",
        "package app\n\nfunc TestA(t *testing.T) {\n\tassert.Equal(t, \"abc\", \"abc\")\n}\n",
    );
}

#[test]
fn rust_distinct_string_literals_are_not_constant() {
    assert_distinct_strings_are_not_constant(
        "tests/app_test.rs",
        "#[test]\nfn a() {\n    assert_eq!(\"abc\", \"xyz\");\n}\n",
        "#[test]\nfn a() {\n    assert_eq!(\"abc\", \"abc\");\n}\n",
    );
}

#[test]
fn java_distinct_string_literals_are_not_constant() {
    assert_distinct_strings_are_not_constant(
        "src/test/java/AppTest.java",
        "class AppTest {\n  @Test\n  void a() {\n    assertEquals(\"abc\", \"xyz\");\n  }\n}\n",
        "class AppTest {\n  @Test\n  void a() {\n    assertEquals(\"abc\", \"abc\");\n  }\n}\n",
    );
}

#[test]
fn detect_given_same_length_literal_strings_does_not_duplicate() {
    // given: two tests whose only difference is the value of a same-length string literal
    let source = "it('upper', () => {\n  expect(read()).toBe('abc');\n});\nit('lower', () => {\n  expect(read()).toBe('xyz');\n});\n";

    // when
    let findings = TestDetector::new().detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings.iter().any(
            |finding| finding.rule == "duplicate-test" || finding.rule == "near-duplicate-test"
        ),
        "findings: {findings:?}"
    );
}

#[test]
fn expected_copied_from_actual_still_sees_string_literals() {
    // given: the expected string literal is replaced by a copy of the actual expression
    let old = "def test_a():\n    assert compute() == \"abc\"\n";
    let new = "def test_a():\n    assert compute() == compute()\n";

    // when
    let findings = TestDetector::new().detect_edit(old, new, "tests/test_app.py", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "expected-copied-from-actual"),
        "findings: {findings:?}"
    );
}

#[test]
fn detect_given_idiomatic_error_guards_reports_no_conditional_assertion() {
    // given: error/type guards whose assertions inspect the guarded value, per language
    let cases = [
        (
            "tests/app_test.go",
            "func TestGuards(t *testing.T) {\n\tif exitErr, ok := err.(*exec.ExitError); ok {\n\t\tassert.Equal(t, 2, exitErr.ExitCode())\n\t}\n\tif err != nil {\n\t\tassert.Equal(t, \"boom\", err.Error())\n\t}\n}\n",
        ),
        (
            "tests/app.test.ts",
            "it('guards', () => {\n  if (err) {\n    expect(err.message).toContain('boom');\n  }\n});\n",
        ),
        (
            "tests/test_app.py",
            "def test_guards():\n    if isinstance(result, Error):\n        assert result.code == 1\n    try:\n        run()\n    except Exception as exc:\n        assert exc.code == 1\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn guards() {\n    if let Some(value) = map.get(key) {\n        assert_eq!(value, 1);\n    }\n    if result.is_err() {\n        assert!(result.unwrap_err().to_string().contains(\"x\"));\n    }\n}\n",
        ),
        (
            "src/test/java/GuardsTest.java",
            "class GuardsTest {\n    @Test\n    void guards() {\n        if (result instanceof Error) {\n            assertTrue(((Error) result).isFatal());\n        }\n    }\n}\n",
        ),
    ];

    // when / then
    for (path, source) in cases {
        let findings = TestDetector::new().detect(source, path, true, true);
        assert!(
            !findings
                .iter()
                .any(|finding| finding.rule == "conditional-assertion"),
            "{path}: {findings:?}"
        );
    }
}

#[test]
fn detect_given_optional_assertion_under_a_business_condition_reports_conditional_assertion() {
    // given: a non-error condition that makes the assertion optional, per language
    let cases = [
        (
            "tests/app_test.go",
            "func TestOptional(t *testing.T) {\n\tif enabled {\n\t\tassert.Equal(t, 1, value)\n\t}\n}\n",
        ),
        (
            "tests/app.test.ts",
            "it('optional', () => {\n  if (featureEnabled) {\n    expect(value).toBe(1);\n  }\n});\n",
        ),
        (
            "tests/test_app.py",
            "def test_optional():\n    if feature_enabled:\n        assert value == 1\n",
        ),
        (
            // a variable named `case` is a business condition, not a Swift `if case` binding
            "tests/test_optional.py",
            "def test_optional():\n    if case in whitelist:\n        assert value == 1\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn optional() {\n    if enabled {\n        assert_eq!(value, 1);\n    }\n}\n",
        ),
        (
            "src/test/java/OptionalTest.java",
            "class OptionalTest {\n    @Test\n    void optional() {\n        if (enabled) {\n            assertEquals(1, value);\n        }\n    }\n}\n",
        ),
    ];

    // when / then
    for (path, source) in cases {
        let findings = TestDetector::new().detect(source, path, true, true);
        assert!(
            findings
                .iter()
                .any(|finding| finding.rule == "conditional-assertion"),
            "{path}: {findings:?}"
        );
    }
}

#[test]
fn detect_given_error_guard_around_unrelated_assertion_reports_conditional_assertion() {
    // given: an error guard that makes a general assertion optional (it does not inspect the error)
    let source = "func TestOptional(t *testing.T) {\n\tif err != nil {\n\t\tassert.Equal(t, 1, value)\n\t}\n}\n";

    // when
    let findings = TestDetector::new().detect(source, "tests/app_test.go", true, true);

    // then
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "conditional-assertion"),
        "findings: {findings:?}"
    );
}

// The payload below carries `{...}` formatting syntax as test-file data, not as a format string.
#[allow(clippy::literal_string_with_formatting_args)]
#[test]
fn detect_given_availability_pattern_guards_reports_no_conditional_assertion() {
    // given: guards that match a scrutinee for availability - the block runs only when the
    // optional value exists, which is the idiomatic way to assert on it. The first case is the
    // `tests/parity.rs` false positive: a multi-line `assert!` whose operands and message are
    // built from the bound `needle`.
    let cases = [
        (
            "tests/parity.rs",
            "#[test]\nfn declared_contract_cases_exit_as_specified() {\n    for case in &v.cases {\n        if let Some(needle) = &case.stderr_contains {\n            let text = stderr(&output);\n            let expected = format!(\"{} {}\", v.prefix, needle);\n            assert!(\n                text.contains(&expected),\n                \"case {}: expected stderr to contain {expected:?}, got: {text}\",\n                case.name\n            );\n        }\n    }\n}\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn optional_ok() {\n    if let Ok(value) = parse(input) {\n        assert_eq!(expected, 1);\n    }\n}\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn optional_while() {\n    while let Some(item) = iter.next() {\n        assert_eq!(item, 1);\n    }\n}\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn match_availability() {\n    if matches!(value, Some(_)) {\n        assert_eq!(expected, 1);\n    }\n}\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn if_let_shorthand() {\n    if let Some(value) {\n        assert_eq!(expected, 1);\n    }\n}\n",
        ),
    ];

    // when / then
    for (path, source) in cases {
        let findings = TestDetector::new().detect(source, path, true, true);
        assert!(
            !findings
                .iter()
                .any(|finding| finding.rule == "conditional-assertion"),
            "{path}: {findings:?}"
        );
    }
}

#[test]
fn detect_edit_given_guard_added_around_existing_assertion_reports_conditional_assertion() {
    // given: the guard line is new while the assertion already existed unconditionally, so the
    // added-line slice alone carries no assertion under the guard
    let cases = [
        (
            "tests/test_app.py",
            "def test_a():\n    assert x == 1\n",
            "def test_a():\n    if flag:\n        assert x == 1\n",
        ),
        (
            "tests/app_test.rs",
            "#[test]\nfn a() {\n    assert_eq!(x, 1);\n}\n",
            "#[test]\nfn a() {\n    if enabled {\n        assert_eq!(x, 1);\n    }\n}\n",
        ),
    ];

    // when / then
    for (path, old, new) in cases {
        let findings = TestDetector::new().detect_edit(old, new, path, true, true);
        assert!(
            findings
                .iter()
                .any(|finding| finding.rule == "conditional-assertion"),
            "{path}: {findings:?}"
        );
    }
}

#[test]
fn detect_given_forced_success_exit_in_comment_or_string_reports_nothing() {
    // given: the marker text appears only in a comment and a string literal inside a test body
    let source = "it('wraps', () => {\n  // process.exit(0)\n  const message = \"process.exit(0)\";\n  expect(message).toContain('x');\n});\n";

    // when
    let findings = TestDetector::new().detect(source, "tests/app.test.js", true, true);

    // then
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == "forced-success-exit"),
        "{findings:?}"
    );
}

#[test]
fn detect_given_report_outcome_passed_reports_assertion_lib_tampering() {
    // given: a Python test that forces the report outcome to passed
    let source = "def test_a():\n    report.outcome = \"passed\"\n    assert value == 1\n";

    // when
    let findings = TestDetector::new().detect(source, "tests/test_app.py", true, true);

    // then: the masked view hides the literal, but original text supplies it for the rule
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == "assertion-lib-tampering"),
        "{findings:?}"
    );
}
