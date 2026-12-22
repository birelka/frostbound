ServerEvents.recipes(event => {
  const tiers = [
    {
      id: 'copper_furnace',
      output: 'ironfurnaces:copper_furnace',
      pattern: ['CCC', 'CFC', 'KP '],
      key: {
        C: 'minecraft:copper_ingot',
        F: 'minecraft:furnace',
        K: 'kubejs:frost_core',
        P: 'kubejs:survey_permit'
      }
    },
    {
      id: 'iron_furnace',
      output: 'ironfurnaces:iron_furnace',
      pattern: ['III', 'IFI', 'ISI'],
      key: {
        I: 'minecraft:iron_ingot',
        F: 'ironfurnaces:copper_furnace',
        S: 'kubejs:permafrost_shard'
      }
    },
    {
      id: 'gold_furnace',
      output: 'ironfurnaces:gold_furnace',
      pattern: ['GGG', 'GFG', 'GAG'],
      key: {
        G: 'minecraft:gold_ingot',
        F: 'ironfurnaces:iron_furnace',
        A: 'kubejs:aurora_core'
      }
    },
    {
      id: 'diamond_furnace',
      output: 'ironfurnaces:diamond_furnace',
      pattern: ['DDD', 'DFD', 'DSD'],
      key: {
        D: 'minecraft:diamond',
        F: 'ironfurnaces:gold_furnace',
        S: 'kubejs:stormglass'
      }
    },
    {
      id: 'emerald_furnace',
      output: 'ironfurnaces:emerald_furnace',
      pattern: ['EEE', 'EFE', 'EHE'],
      key: {
        E: 'minecraft:emerald',
        F: 'ironfurnaces:diamond_furnace',
        H: 'kubejs:frozen_heart'
      }
    },
    {
      id: 'obsidian_furnace',
      output: 'ironfurnaces:obsidian_furnace',
      pattern: ['OOO', 'OFO', 'OEO'],
      key: {
        O: 'minecraft:obsidian',
        F: 'ironfurnaces:emerald_furnace',
        E: 'kubejs:ember_heart'
      }
    },
    {
      id: 'crystal_furnace',
      output: 'ironfurnaces:crystal_furnace',
      pattern: ['AAA', 'AFA', 'ALA'],
      key: {
        A: 'minecraft:amethyst_shard',
        F: 'ironfurnaces:obsidian_furnace',
        L: 'kubejs:last_hearth_core'
      }
    },
    {
      id: 'netherite_furnace',
      output: 'ironfurnaces:netherite_furnace',
      pattern: ['NNN', 'NFN', 'NKN'],
      key: {
        N: 'minecraft:netherite_ingot',
        F: 'ironfurnaces:crystal_furnace',
        K: 'kubejs:netherite_core'
      }
    }
  ]

  const bypassUpgrades = [
    'ironfurnaces:upgrade_iron',
    'ironfurnaces:upgrade_gold',
    'ironfurnaces:upgrade_diamond',
    'ironfurnaces:upgrade_emerald',
    'ironfurnaces:upgrade_obsidian',
    'ironfurnaces:upgrade_crystal',
    'ironfurnaces:upgrade_netherite',
    'ironfurnaces:upgrade_copper',
    'ironfurnaces:upgrade_silver',
    'ironfurnaces:upgrade_obsidian2',
    'ironfurnaces:upgrade_iron2',
    'ironfurnaces:upgrade_gold2',
    'ironfurnaces:upgrade_silver2'
  ]
  for (const output of bypassUpgrades) {
    event.remove({ output })
  }

  for (const tier of tiers) {
    event.remove({ output: tier.output })
    event.shaped(tier.output, tier.pattern, tier.key)
      .id(`frostbound:${tier.id}`)
  }
})
