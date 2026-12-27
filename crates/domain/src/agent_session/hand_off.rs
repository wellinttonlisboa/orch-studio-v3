//! Moving the work of a conversation to another one.

/// What the agent hears when its conversation goes on in another one. A person reads the answer,
/// and may change it, before anybody else does.
pub const HAND_OFF_REQUEST: &str = "\
Write a summary of this conversation for an agent that will go on with the work and knows nothing \
about it. Do not change anything and do not go on with the work now.

Say, in this order and only where there is something to say: what the person wants; what was \
decided, and why; what was already done, with the paths of the files; what is left, with the next \
step first; and what did not work, so that nobody tries it again. Tell what is a fact and what you \
only suppose.

Write in the language of the person, in plain sentences or short lists, without an introduction. \
Leave out passwords, keys, and tokens. Keep it under 500 words.";
