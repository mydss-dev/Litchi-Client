import 'package:flutter_test/flutter_test.dart';
import 'package:litchi_client/shared/models/app_models.dart';
import 'package:litchi_client/shared/services/plan_data_service.dart';

void main() {
  test('finds plan by numeric id string', () {
    const plans = [
      PlanModel(
        id: 'basic',
        title: 'Basic',
        capacity: '100 GB',
        category: PlanCategory.recurring,
      ),
      PlanModel(
        id: '12',
        title: 'Pro',
        capacity: '500 GB',
        category: PlanCategory.recurring,
      ),
    ];

    expect(PlanDataService.planById(plans, 12)?.title, 'Pro');
    expect(PlanDataService.planById(plans, 99), isNull);
    expect(PlanDataService.planById(plans, null), isNull);
  });

  test('fresh plan title replaces stale account plan name', () {
    const user = UserModel(
      name: 'Tester',
      plan: 'Old Pro Name',
      avatarLetter: 'T',
      expiry: '2026-12-31',
    );
    const plans = [
      PlanModel(
        id: '12',
        title: 'Litchi Pro',
        capacity: '500 GB',
        category: PlanCategory.recurring,
      ),
    ];

    final updated = PlanDataService.syncCurrentPlanTitle(
      user: user,
      plans: plans,
      currentPlanId: 12,
    );

    expect(updated?.plan, 'Litchi Pro');
    expect(
      PlanDataService.syncCurrentPlanTitle(
        user: updated,
        plans: plans,
        currentPlanId: 12,
      ),
      isNull,
    );
  });
}
