from fw import approx
from fw.api import FitStatsOptions, ItemStatsOptions, StatCapRegenOptions, StatCapSrcKinds, StatsOptionCapBalance


def test_ship_modified(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_amount_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: -20}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 518.76, eve_regen_attr_id: 233437.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(5.555663)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(5.555663)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(4.44453)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(4.44453)
    # Action
    api_rig.remove()
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(5.555663)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(5.555663)


def test_ship_no_value(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0


def test_ship_absent(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance is None


def test_struct(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_struct_id = client.mk_eve_struct(attrs={eve_amount_attr_id: 725000, eve_regen_attr_id: 4317806.592})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_struct_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(419.773318)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(419.773318)


def test_incorrect_item_kind(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_drone_id = client.mk_eve_drone(attrs={eve_amount_attr_id: 518.76, eve_regen_attr_id: 233437.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id)
    # Verification
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_drone_stats.cap_balance is None


def test_src_kind(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 518.76, eve_regen_attr_id: 233437.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_options = [
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds()),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(default=True, regen=False)),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(default=False, regen=True))]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(5.555663), 0, approx(5.555663)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(5.555663), 0, approx(5.555663)]


def test_cap_perc(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 518.76, eve_regen_attr_id: 233437.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_options = [
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(regen=StatCapRegenOptions(cap_perc=0.25))),
        StatsOptionCapBalance(),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(regen=StatCapRegenOptions(cap_perc=0))),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(regen=StatCapRegenOptions(cap_perc=0.7))),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(regen=StatCapRegenOptions())),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(regen=StatCapRegenOptions(cap_perc=0.9))),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(regen=StatCapRegenOptions(cap_perc=1)))]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [
        approx(5.555663), approx(5.555663), 0, approx(3.036948), approx(5.555663), approx(1.081871), 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [
        approx(5.555663), approx(5.555663), 0, approx(3.036948), approx(5.555663), approx(1.081871), 0]


def test_excluded_items(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_amount_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_amount_attr_id)
    eve_amount_effect_id = client.mk_eve_effect(mod_info=[eve_amount_mod])
    eve_regen_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_regen_attr_id)
    eve_regen_effect_id = client.mk_eve_effect(mod_info=[eve_regen_mod])
    eve_amount_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: 20}, eff_ids=[eve_amount_effect_id])
    eve_regen_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: -20}, eff_ids=[eve_regen_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 1000, eve_regen_attr_id: 100000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_amount_rig = api_fit.add_rig(type_id=eve_amount_rig_id)
    api_regen_rig = api_fit.add_rig(type_id=eve_regen_rig_id)
    # Verification - regen is calculated without modifications excluded items apply to ship's cap
    # amount and recharge time, so the effect of two items is not the sum of their own effects
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[api_amount_rig.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_regen_rig.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_amount_rig.id, api_regen_rig.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(37.5), approx(31.25), approx(30), approx(25)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(37.5), approx(31.25), approx(30), approx(25)]
    # Verification - ship attributes themselves are not affected
    api_ship.update()
    assert api_ship.attrs[eve_amount_attr_id].modified == approx(1200)
    assert api_ship.attrs[eve_regen_attr_id].modified == approx(80000)


def test_excluded_items_stacking(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity, stackable=False)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_amount_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig1_id = client.mk_eve_item(attrs={eve_mod_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig2_id = client.mk_eve_item(attrs={eve_mod_attr_id: 10}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 1000, eve_regen_attr_id: 100000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rig1 = api_fit.add_rig(type_id=eve_rig1_id)
    api_rig2 = api_fit.add_rig(type_id=eve_rig2_id)
    # Verification - with the stronger modification excluded, the weaker one is no longer penalized
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[api_rig1.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_rig2.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_rig1.id, api_rig2.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(32.60736), approx(27.5), approx(30), approx(25)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(32.60736), approx(27.5), approx(30), approx(25)]


def test_excluded_items_indirect(client, consts):
    # An item which changes how strongly another item modifies ship's cap does not modify it itself
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_direct_attr_id = client.mk_eve_attr()
    eve_indirect_attr_id = client.mk_eve_attr()
    eve_direct_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_direct_attr_id,
        affectee_attr_id=eve_amount_attr_id)
    eve_direct_effect_id = client.mk_eve_effect(mod_info=[eve_direct_mod])
    eve_indirect_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_indirect_attr_id,
        affectee_attr_id=eve_direct_attr_id)
    eve_indirect_effect_id = client.mk_eve_effect(mod_info=[eve_indirect_mod])
    eve_direct_rig_id = client.mk_eve_item(attrs={eve_direct_attr_id: 20}, eff_ids=[eve_direct_effect_id])
    eve_indirect_rig_id = client.mk_eve_item(attrs={eve_indirect_attr_id: 50}, eff_ids=[eve_indirect_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 1000, eve_regen_attr_id: 100000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_direct_rig = api_fit.add_rig(type_id=eve_direct_rig_id)
    api_indirect_rig = api_fit.add_rig(type_id=eve_indirect_rig_id)
    # Verification
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[api_indirect_rig.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_direct_rig.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_indirect_rig.id, api_direct_rig.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(32.5), approx(32.5), approx(25), approx(25)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(32.5), approx(32.5), approx(25), approx(25)]


def test_attr_regen_zero(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 518.76, eve_regen_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0


def test_attr_both_zero(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 0, eve_regen_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0


def test_ship_not_loaded(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance is None
