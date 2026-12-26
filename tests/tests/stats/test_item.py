from fw.api import ItemStatsOptions


def test_skill(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_hp_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hp)
    eve_speed_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_velocity)
    eve_skill_id = client.mk_eve_skill(
        attrs={eve_use_attr_id: 100, eve_hp_attr_id: 100, eve_speed_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    api_skill_stats = api_skill.get_stats(options=ItemStatsOptions(
        cpu_use=True,
        powergrid_use=True,
        hp=True,
        resists=True,
        cap_amount=True,
        speed=True,
        sig_radius=True,
        can_warp=True))
    assert api_skill_stats.cpu_use is None
    assert api_skill_stats.powergrid_use is None
    assert api_skill_stats.hp is None
    assert api_skill_stats.resists is None
    assert api_skill_stats.cap_amount is None
    assert api_skill_stats.speed is None
    assert api_skill_stats.sig_radius is None
    assert api_skill_stats.can_warp is None
