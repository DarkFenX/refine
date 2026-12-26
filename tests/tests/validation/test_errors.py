from fw.api import ValOptions


def test_sol_param_malformed(client):
    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification
    api_sol.validate_single(
        options=ValOptions(cpu_optimistic=True),
        val_result_mode='random',
        status_code=400,
        json_predicate={'code': 'PRM-001', 'message': 're:.+'})


def test_fit_param_malformed(client):
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    api_fit.validate_single(
        options=ValOptions(cpu_optimistic=True),
        val_result_mode='random',
        status_code=400,
        json_predicate={'code': 'PRM-001', 'message': 're:.+'})
