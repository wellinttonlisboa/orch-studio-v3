-- The app describes its own profiles in each language. What a person wrote stays.
UPDATE agent_profiles SET role = '' WHERE is_builtin = 1 AND role IN (
    'Specification refinement',
    'Architecture and task planning',
    'Implementation and prompts',
    'Test design and review',
    'Review and verdict support',
    'Controlled release operations'
);
