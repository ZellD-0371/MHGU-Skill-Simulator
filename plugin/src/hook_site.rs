//! What sits at a hook site before we hook it (input.rs check_site). Free of Forge so the PC tests run it as is.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    /// The game's own code
    Original,
    /// Another mod's Forge hook: we chain after it
    Chained,
    /// Something else (only logged: the hook is installed anyway)
    Unknown,
}

/// `words`: the site's code now, `expected`: the game's code there, `site`: its address.
/// A Forge hook is `ldr pc, [pc, #-4]`, the jump target, then the rest of the original code. The target can be anywhere
/// a plugin is loaded, including Recomp 0.21.1's second plugin region at 0xF0100000 (KatSmithy hooks +0x3de4f8 from
/// there): an upper bound wrongly called its chain unknown code. As Wishlist's hook_guard forge_jump, only a null,
/// misaligned or self-pointing target is refused.
pub fn classify(words: &[u32], expected: &[u32], site: u32) -> Site {
    if words == expected {
        return Site::Original;
    }
    let jump = words.len() >= 2 && words[0] == 0xe51f_f004 && {
        let target = words[1];
        target >= 0x10000 && target & 3 == 0 && target != site
    };
    if jump && words.get(2..) == expected.get(2..) { Site::Chained } else { Site::Unknown }
}
