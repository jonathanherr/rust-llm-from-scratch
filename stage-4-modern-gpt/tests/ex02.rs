use modern_gpt::ex02_config::*;

#[test]
fn depth_sets_the_rest() {
    let config = GptConfig::builder(1000).depth(6).build().unwrap();
    let expected = GptConfig {
        vocab_size: 1000,
        context: 256,
        depth: 6,
        width: 384,
        heads: 6,
        kv_heads: 6,
    };
    assert_eq!(config, expected);
    assert_eq!(config.head_size(), 64);
}

#[test]
fn everything_can_be_set() {
    let config = GptConfig::builder(50)
        .context(32)
        .depth(2)
        .width(48)
        .heads(4)
        .kv_heads(2)
        .build()
        .unwrap();
    assert_eq!((config.context, config.width), (32, 48));
    assert_eq!((config.heads, config.kv_heads), (4, 2));
}

#[test]
fn mistakes_are_caught() {
    let builder = GptConfig::builder(50);
    assert_eq!(
        GptConfig::builder(0).build(),
        Err(ConfigError::Zero("vocab_size"))
    );
    assert_eq!(
        builder.clone().depth(0).build(),
        Err(ConfigError::Zero("depth"))
    );
    assert_eq!(
        builder.clone().heads(0).build(),
        Err(ConfigError::Zero("heads"))
    );
    assert_eq!(
        builder.clone().kv_heads(0).build(),
        Err(ConfigError::Zero("kv_heads"))
    );
    assert_eq!(
        builder.clone().width(100).heads(3).build(),
        Err(ConfigError::HeadsDontDivideWidth)
    );
    assert_eq!(
        builder.clone().heads(4).kv_heads(3).build(),
        Err(ConfigError::KvHeadsDontDivideHeads)
    );
    assert_eq!(
        builder.width(12).heads(4).build(),
        Err(ConfigError::OddHeadSize)
    );
}

#[test]
fn survives_json() {
    let config = GptConfig::builder(1000).build().unwrap();
    let json = serde_json::to_string(&config).unwrap();
    assert!(json.contains("\"vocab_size\":1000"));
    assert_eq!(serde_json::from_str::<GptConfig>(&json).unwrap(), config);
}
