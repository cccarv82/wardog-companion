"""Preserve source item units and equipment records for the native kit planner."""
def loadout_data(items, equipment, weapons):
    fields = ['id', 'name', 'description', 'tags', 'grid', 'maxStack', 'weight',
              'unlock', 'vendor', 'developer']
    return {
        'items': [{k: i[k] for k in fields if k in i}
                  for i in items['items'] if i.get('kind') == 'item'],
        'armor': equipment.get('armor', []),
        'weightClasses': equipment.get('weightClasses', []),
        'calibers': {w['id'].lower(): w.get('calibers', []) for w in weapons['weapons']},
    }
