use crate::token::SourceLocation;

/// Mode of the parser: math or text. Matches KaTeX's Mode type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Math,
    Text,
}

/// Style string for \displaystyle, \textstyle etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleStr {
    Display,
    Text,
    Script,
    Scriptscript,
}

/// Atom family: determines spacing behavior. Matches KaTeX's Atom type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomFamily {
    Bin,
    Close,
    Inner,
    Open,
    Punct,
    Rel,
}

/// A measurement with number and unit (e.g., "3pt", "1em").
#[derive(Debug, Clone)]
pub struct Measurement {
    pub number: f64,
    pub unit: String,
}

/// Column alignment spec for array environments.
#[derive(Debug, Clone)]
pub struct AlignSpec {
    pub align_type: AlignType,
    /// Explicit `array` columns use `l`, `c` or `r`. Each vertical rule has its own `|` entry.
    pub align: Option<String>,
    pub pregap: Option<f64>,
    pub postgap: Option<f64>,
}

#[derive(Debug, Clone)]
pub enum AlignType {
    Align,
    Separator,
}

/// One node in the owned syntax tree returned by [`crate::parse`].
///
/// Pattern-match on the variant to read its children. The optional `loc`
/// field refers to the original input, even after macro expansion. Structural
/// nodes may have no source range. A node's [`Self::symbol_text`] can differ
/// from its source spelling.
///
/// # Examples
///
/// ```
/// use helixtex::{parse, ParseNode as N};
///
/// let tree = parse(r"x_i^2")?;
/// let [N::SupSub { base: Some(base), sub: Some(sub), sup: Some(sup), .. }]
///     = tree.as_slice() else { panic!("Expected both scripts") };
/// assert_eq!(base.symbol_text(), Some("x"));
/// assert_eq!(sub.symbol_text(), Some("i"));
/// assert_eq!(sup.symbol_text(), Some("2"));
/// # Ok::<(), String>(())
/// ```
#[derive(Debug, Clone)]
pub enum ParseNode {
    // =========================================================================
    // Symbol-based nodes (from symbols.js lookup in Parser.parseSymbol)
    // =========================================================================
    /// A symbol whose family determines surrounding math spacing.
    Atom {
        mode: Mode,
        family: AtomFamily,
        text: String,
        loc: Option<SourceLocation>,
    },

    MathOrd {
        mode: Mode,
        text: String,
        loc: Option<SourceLocation>,
    },

    TextOrd {
        mode: Mode,
        text: String,
        loc: Option<SourceLocation>,
    },

    OpToken {
        mode: Mode,
        text: String,
        loc: Option<SourceLocation>,
    },

    AccentToken {
        mode: Mode,
        text: String,
        loc: Option<SourceLocation>,
    },

    SpacingNode {
        mode: Mode,
        text: String,
        loc: Option<SourceLocation>,
    },

    // =========================================================================
    // Structural nodes
    // =========================================================================
    /// A group of expressions. An explicit empty group has an empty body.
    OrdGroup {
        mode: Mode,
        body: Vec<ParseNode>,
        semisimple: Option<bool>,
        loc: Option<SourceLocation>,
    },

    /// Scripts on a common base. A leading script such as `_i` has no base.
    SupSub {
        mode: Mode,
        base: Option<Box<ParseNode>>,
        sup: Option<Box<ParseNode>>,
        sub: Option<Box<ParseNode>>,
        loc: Option<SourceLocation>,
    },

    // =========================================================================
    // Function-generated nodes
    // =========================================================================
    /// A fraction, binomial or infix fraction. Explicit styles wrap this in [`Self::Styling`].
    GenFrac {
        mode: Mode,
        continued: bool,
        numer: Box<ParseNode>,
        denom: Box<ParseNode>,
        has_bar_line: bool,
        left_delim: Option<String>,
        right_delim: Option<String>,
        bar_size: Option<Measurement>,
        loc: Option<SourceLocation>,
    },

    /// A radical with an optional index and a required radicand.
    Sqrt {
        mode: Mode,
        body: Box<ParseNode>,
        index: Option<Box<ParseNode>>,
        loc: Option<SourceLocation>,
    },

    Accent {
        mode: Mode,
        label: String,
        is_stretchy: Option<bool>,
        is_shifty: Option<bool>,
        base: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    AccentUnder {
        mode: Mode,
        label: String,
        is_stretchy: Option<bool>,
        is_shifty: Option<bool>,
        base: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    /// A built-in operator or a group treated as an operator.
    Op {
        mode: Mode,
        limits: bool,
        always_handle_sup_sub: Option<bool>,
        suppress_base_shift: Option<bool>,
        parent_is_sup_sub: bool,
        symbol: bool,
        name: Option<String>,
        body: Option<Vec<ParseNode>>,
        loc: Option<SourceLocation>,
    },

    /// An operator name built from expressions, possibly expanded from a macro.
    OperatorName {
        mode: Mode,
        body: Vec<ParseNode>,
        always_handle_sup_sub: bool,
        limits: bool,
        parent_is_sup_sub: bool,
        loc: Option<SourceLocation>,
    },

    /// A requested math font applied to a subtree.
    Font {
        mode: Mode,
        font: String,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Size {
        mode: Mode,
        value: Measurement,
        is_blank: bool,
        loc: Option<SourceLocation>,
    },

    /// A style override. A text box wraps its text group at [`StyleStr::Text`].
    Styling {
        mode: Mode,
        style: StyleStr,
        body: Vec<ParseNode>,
        loc: Option<SourceLocation>,
    },

    DelimSizing {
        mode: Mode,
        size: u8,
        mclass: String,
        delim: String,
        loc: Option<SourceLocation>,
    },

    /// A pair of scalable delimiters. A dot hides the corresponding side.
    LeftRight {
        mode: Mode,
        body: Vec<ParseNode>,
        left: String,
        right: String,
        loc: Option<SourceLocation>,
    },

    LeftRightRight {
        mode: Mode,
        delim: String,
        loc: Option<SourceLocation>,
    },

    /// A delimiter inside the enclosing [`Self::LeftRight`] pair.
    Middle {
        mode: Mode,
        delim: String,
        loc: Option<SourceLocation>,
    },

    Overline {
        mode: Mode,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Underline {
        mode: Mode,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Rule {
        mode: Mode,
        shift: Option<Measurement>,
        width: Measurement,
        height: Measurement,
        loc: Option<SourceLocation>,
    },

    Kern {
        mode: Mode,
        dimension: Measurement,
        loc: Option<SourceLocation>,
    },

    Phantom {
        mode: Mode,
        body: Vec<ParseNode>,
        loc: Option<SourceLocation>,
    },

    VPhantom {
        mode: Mode,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Smash {
        mode: Mode,
        body: Box<ParseNode>,
        smash_height: bool,
        smash_depth: bool,
        loc: Option<SourceLocation>,
    },

    MClass {
        mode: Mode,
        mclass: String,
        body: Vec<ParseNode>,
        is_character_box: bool,
        loc: Option<SourceLocation>,
    },

    /// Rows of cells. Preserve uneven row lengths and explicit empty cells.
    /// `cols` interleaves columns and separators. Horizontal rules precede
    /// each row, with one final entry below the last row.
    Array {
        mode: Mode,
        body: Vec<Vec<ParseNode>>,
        row_gaps: Vec<Option<Measurement>>,
        hlines_before_row: Vec<Vec<bool>>,
        cols: Option<Vec<AlignSpec>>,
        col_separation_type: Option<String>,
        hskip_before_and_after: Option<bool>,
        add_jot: Option<bool>,
        arraystretch: f64,
        loc: Option<SourceLocation>,
    },

    Environment {
        mode: Mode,
        name: String,
        name_group: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Cr {
        mode: Mode,
        new_line: bool,
        size: Option<Measurement>,
        loc: Option<SourceLocation>,
    },

    Infix {
        mode: Mode,
        replace_with: String,
        size: Option<Measurement>,
        loc: Option<SourceLocation>,
    },

    Internal {
        mode: Mode,
        loc: Option<SourceLocation>,
    },

    HorizBrace {
        mode: Mode,
        label: String,
        is_over: bool,
        base: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Enclose {
        mode: Mode,
        label: String,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    Lap {
        mode: Mode,
        alignment: String,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    /// Four alternatives in display, text, script and scriptscript order.
    MathChoice {
        mode: Mode,
        display: Vec<ParseNode>,
        text: Vec<ParseNode>,
        script: Vec<ParseNode>,
        scriptscript: Vec<ParseNode>,
        loc: Option<SourceLocation>,
    },

    VCenter {
        mode: Mode,
        body: Box<ParseNode>,
        loc: Option<SourceLocation>,
    },

    XArrow {
        mode: Mode,
        label: String,
        body: Box<ParseNode>,
        below: Option<Box<ParseNode>>,
        loc: Option<SourceLocation>,
    },

    Pmb {
        mode: Mode,
        mclass: String,
        body: Vec<ParseNode>,
        loc: Option<SourceLocation>,
    },
}

// ── Helper methods ──────────────────────────────────────────────────────────

impl ParseNode {
    pub fn mode(&self) -> Mode {
        match self {
            Self::Atom { mode, .. }
            | Self::MathOrd { mode, .. }
            | Self::TextOrd { mode, .. }
            | Self::OpToken { mode, .. }
            | Self::AccentToken { mode, .. }
            | Self::SpacingNode { mode, .. }
            | Self::OrdGroup { mode, .. }
            | Self::SupSub { mode, .. }
            | Self::GenFrac { mode, .. }
            | Self::Sqrt { mode, .. }
            | Self::Accent { mode, .. }
            | Self::AccentUnder { mode, .. }
            | Self::Op { mode, .. }
            | Self::OperatorName { mode, .. }
            | Self::Font { mode, .. }
            | Self::Size { mode, .. }
            | Self::Styling { mode, .. }
            | Self::DelimSizing { mode, .. }
            | Self::LeftRight { mode, .. }
            | Self::LeftRightRight { mode, .. }
            | Self::Middle { mode, .. }
            | Self::Overline { mode, .. }
            | Self::Underline { mode, .. }
            | Self::Rule { mode, .. }
            | Self::Kern { mode, .. }
            | Self::Phantom { mode, .. }
            | Self::VPhantom { mode, .. }
            | Self::Smash { mode, .. }
            | Self::MClass { mode, .. }
            | Self::Array { mode, .. }
            | Self::Environment { mode, .. }
            | Self::Cr { mode, .. }
            | Self::Infix { mode, .. }
            | Self::Internal { mode, .. }
            | Self::HorizBrace { mode, .. }
            | Self::Enclose { mode, .. }
            | Self::Lap { mode, .. }
            | Self::MathChoice { mode, .. }
            | Self::VCenter { mode, .. }
            | Self::XArrow { mode, .. }
            | Self::Pmb { mode, .. } => *mode,
        }
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Atom { .. } => "atom",
            Self::MathOrd { .. } => "mathord",
            Self::TextOrd { .. } => "textord",
            Self::OpToken { .. } => "op-token",
            Self::AccentToken { .. } => "accent-token",
            Self::SpacingNode { .. } => "spacing",
            Self::OrdGroup { .. } => "ordgroup",
            Self::SupSub { .. } => "supsub",
            Self::GenFrac { .. } => "genfrac",
            Self::Sqrt { .. } => "sqrt",
            Self::Accent { .. } => "accent",
            Self::AccentUnder { .. } => "accentUnder",
            Self::Op { .. } => "op",
            Self::OperatorName { .. } => "operatorname",
            Self::Font { .. } => "font",
            Self::Size { .. } => "size",
            Self::Styling { .. } => "styling",
            Self::DelimSizing { .. } => "delimsizing",
            Self::LeftRight { .. } => "leftright",
            Self::LeftRightRight { .. } => "leftright-right",
            Self::Middle { .. } => "middle",
            Self::Overline { .. } => "overline",
            Self::Underline { .. } => "underline",
            Self::Rule { .. } => "rule",
            Self::Kern { .. } => "kern",
            Self::Phantom { .. } => "phantom",
            Self::VPhantom { .. } => "vphantom",
            Self::Smash { .. } => "smash",
            Self::MClass { .. } => "mclass",
            Self::Array { .. } => "array",
            Self::Environment { .. } => "environment",
            Self::Cr { .. } => "cr",
            Self::Infix { .. } => "infix",
            Self::Internal { .. } => "internal",
            Self::HorizBrace { .. } => "horizBrace",
            Self::Enclose { .. } => "enclose",
            Self::Lap { .. } => "lap",
            Self::MathChoice { .. } => "mathchoice",
            Self::VCenter { .. } => "vcenter",
            Self::XArrow { .. } => "xArrow",
            Self::Pmb { .. } => "pmb",
        }
    }

    /// Check if this node is a symbol node (atom or non-atom symbol).
    pub fn is_symbol_node(&self) -> bool {
        matches!(
            self,
            Self::Atom { .. }
                | Self::MathOrd { .. }
                | Self::TextOrd { .. }
                | Self::OpToken { .. }
                | Self::AccentToken { .. }
                | Self::SpacingNode { .. }
        )
    }

    /// Get the text of a symbol node.
    pub fn symbol_text(&self) -> Option<&str> {
        match self {
            Self::Atom { text, .. }
            | Self::MathOrd { text, .. }
            | Self::TextOrd { text, .. }
            | Self::OpToken { text, .. }
            | Self::AccentToken { text, .. }
            | Self::SpacingNode { text, .. } => Some(text),
            _ => None,
        }
    }

    /// Normalize an argument: if it's an ordgroup with a single element, unwrap it.
    pub fn normalize_argument(arg: ParseNode) -> ParseNode {
        if let ParseNode::OrdGroup { body, .. } = &arg
            && body.len() == 1
        {
            return body[0].clone();
        }
        arg
    }

    /// Convert an argument to a list: if ordgroup, return body; otherwise wrap in vec.
    pub fn ord_argument(arg: ParseNode) -> Vec<ParseNode> {
        if let ParseNode::OrdGroup { body, .. } = arg {
            body
        } else {
            vec![arg]
        }
    }
}
